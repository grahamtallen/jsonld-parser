use reqwest::Client;
use scraper::{Html, Selector};
use serde_json::Value;

#[tokio::main]
async fn main() -> Result<(), Box<dyn std::error::Error>> {
    let url = "https://schema.org/LocalBusiness".to_string();
    // let query = "rolex oyster 41";
    // let url = format!(
    //     "https://www.ebay.com/sch/i.html?_nkw={}",
    //     query.replace(' ', "+")
    // );

    let client = Client::builder()
        .user_agent("Mozilla/5.0 (compatible; RustScraper/1.0)")
        .build()
        .unwrap();

    let response = client.get(&url).send().await;
    let text = response.unwrap().text().await;

    let document = Html::parse_document(&text.unwrap());

    let selector = Selector::parse(r#"script[type=\"application\/ld\+json\"]"#).unwrap();

    let mut found_any = false;
    for element in document.select(&selector) {
        if let Some(script) = element.first_child().and_then(|n| n.value().as_text()) {
            if let Ok(json) = serde_json::from_str::<Value>(script) {
                if json["@type"] == "LocalBusiness" {
                    found_any = true;
                }
            }
        }
    }
    if !found_any {
        eprintln!("No jsonld found");
        ()
    }
    print!("JSONLD FOUND");

    // dbg!(text);
    Ok(())
}
