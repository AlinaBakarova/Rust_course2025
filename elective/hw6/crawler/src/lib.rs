#![forbid(unsafe_code)]

use futures::stream::{FuturesUnordered, StreamExt};
use linkify::{LinkFinder, LinkKind};
use reqwest::Client;
use std::collections::{HashSet, VecDeque};
use std::sync::Arc;
use tokio::sync::mpsc::{channel, Receiver};
use tokio::sync::Semaphore;

#[derive(Clone, Default)]
pub struct Config {
    pub concurrent_requests: Option<usize>,
}

pub struct Page {
    pub url: String,
    pub body: String,
}

pub struct Crawler {
    config: Config,
}

impl Crawler {
    pub fn new(config: Config) -> Self {
        Crawler { config }
    }
    pub fn run(&mut self, site: String) -> Receiver<Page> {
        let (tx, rx) = channel(100);
        let config = self.config.clone();
        tokio::spawn(async move {
            let client = Client::new();
            let mut visited = HashSet::new();
            let mut queue = VecDeque::new();
            queue.push_back(site.clone());
            visited.insert(site);
            let semaphore = config
                .concurrent_requests
                .map(|limit| Arc::new(Semaphore::new(limit)));
            let mut tasks = FuturesUnordered::new();
            while !queue.is_empty() || !tasks.is_empty() {
                while let Some(url) = queue.pop_front() {
                    let client = client.clone();
                    let tx = tx.clone();
                    let semaphore_clone = semaphore.clone();
                    let task = async move {
                        let _permit = match &semaphore_clone {
                            Some(s) => Some(s.acquire().await),
                            None => None,
                        };
                        match client.get(&url).send().await {
                            Ok(response) => {
                                if let Ok(body) = response.text().await {
                                    let _ = tx
                                        .send(Page {
                                            url: url.clone(),
                                            body: body.clone(),
                                        })
                                        .await;
                                    let mut finder = LinkFinder::new();
                                    finder.kinds(&[LinkKind::Url]);
                                    finder
                                        .links(&body)
                                        .map(|l| l.as_str().to_string())
                                        .collect::<Vec<_>>()
                                } else {
                                    Vec::new()
                                }
                            }
                            Err(_) => Vec::new(),
                        }
                    };
                    tasks.push(task);
                    if let Some(s) = &semaphore {
                        if s.available_permits() == 0 {
                            break;
                        }
                    }
                }
                if let Some(links) = tasks.next().await {
                    for link in links {
                        if !visited.contains(&link) {
                            visited.insert(link.clone());
                            queue.push_back(link);
                        }
                    }
                }
            }
        });
        rx
    }
}
