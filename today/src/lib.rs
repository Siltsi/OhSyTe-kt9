mod birthday;
mod events;
mod providers;
mod filters;

use std::error::Error;
use std::path::Path;

use chrono::{Datelike, Local, NaiveDate};
use serde::Deserialize;

use crate::events::{Category, Event, MonthDay};
use crate::filters::FilterBuilder;
use crate::providers::{csvfile::CSVFileProvider, textfile::TextFileProvider, sqlite::SQLiteProvider};
use providers::{EventProvider, SimpleProvider};

#[derive(Deserialize, Debug)]
pub struct ProviderConfig {
    name: String,
    kind: String,
    resource: String,
}

#[derive(Deserialize, Debug)]
pub struct Config {
    providers: Vec<ProviderConfig>,
}

fn create_providers(config: &Config, config_path: &Path) -> Vec<Box<dyn EventProvider>> {
    // Try to create all the event providers specified in `config`.
    // Put them in a vector of trait objects.
    let mut providers: Vec<Box<dyn EventProvider>> = Vec::new();
    for cfg in config.providers.iter() {
        let path = config_path.join(&cfg.resource);
        match cfg.kind.as_str() {
            "text" => {
                let provider = TextFileProvider::new(&cfg.name, &path);
                providers.push(Box::new(provider));
            }
            "csv" => {
                let provider = CSVFileProvider::new(&cfg.name, &path);
                providers.push(Box::new(provider));
            }
            "sqlite" => {
                let provider = SQLiteProvider::new(&cfg.name, &path);
                providers.push(Box::new(provider));
            }
            _ => {
                eprintln!("Unable to make provider: {:?}", cfg);
            }
        }
    }

    let test_provider = SimpleProvider::new("test");
    providers.push(Box::new(test_provider));

    providers
}

pub fn run(config: &Config, config_path: &Path) -> Result<(), Box<dyn Error>> {
    birthday::handle_birthday();

    let mut events: Vec<Event> = Vec::new();

    let today: NaiveDate = Local::now().date_naive();
    let today_month_day = MonthDay::new(today.month(), today.day());

    let rust_category = Category::new("programming", "rust");

    let filter = FilterBuilder::new()
        //.month_day(today_month_day)
        //.category(rust_category.clone())
        .text("released".to_string())
        .build();

    let providers = create_providers(config, config_path);
    let mut count = 0;

    for provider in providers {
        provider.get_events(&filter, &mut events); // polymorphism at work!
        let new_count = events.len();
        println!(
            "Got {} events from provider '{}'",
            new_count - count,
            provider.name()
        );
        count = new_count;
    }

    for event in events {
        println!("{}", event);
    }

    Ok(())
}
