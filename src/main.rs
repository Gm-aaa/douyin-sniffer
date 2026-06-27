use headless_chrome::{Browser, LaunchOptionsBuilder};
use std::ffi::OsStr;
use std::error::Error;

fn main() -> Result<(), Box<dyn Error>> {
    let args: Vec<String> = std::env::args().collect();
    if args.len() < 2 {
        eprintln!("Usage: {} <url>", args[0]);
        std::process::exit(1);
    }
    let url = &args[1];

    // Launch Chrome in headless mode with bypassed User-Agent and automation disabled
    let browser = Browser::new(
        LaunchOptionsBuilder::default()
            .headless(true)
            .args(vec![
                OsStr::new("--user-agent=Mozilla/5.0 (X11; Linux x86_64) AppleWebKit/537.36 (KHTML, like Gecko) Chrome/120.0.0.0 Safari/537.36"),
                OsStr::new("--disable-blink-features=AutomationControlled"),
            ])
            .build()?
    )?;

    // Create a new tab
    let tab = browser.new_tab()?;

    // Navigate to the target URL and wait until it is fully loaded
    tab.navigate_to(url)?;
    tab.wait_until_navigated()?;

    // JavaScript code to extract the title and the direct play URL from xgplayer's React Fiber state
    let js_code = r#"
        (() => {
            const el = document.querySelector('.xgplayer') || document.querySelector('[class*="video"]');
            if (!el) return null;
            
            const fiberKey = Object.keys(el).find(k => k.startsWith('__reactFiber') || k.startsWith('__reactProps'));
            if (!fiberKey) return null;
            
            const rootNode = el[fiberKey];
            const urls = [];
            const visited = new Set();
            
            function search(obj, depth = 0) {
                if (depth > 40) return;
                if (!obj || typeof obj !== 'object') return;
                if (visited.has(obj)) return;
                visited.add(obj);
                
                for (const key in obj) {
                    try {
                        const val = obj[key];
                        if (typeof val === 'string') {
                            if (val.length > 50 && (val.startsWith('http') || val.startsWith('//')) && (val.includes('douyinvod.com') || val.includes('aweme/v1/play'))) {
                                urls.push(val);
                            }
                        } else if (typeof val === 'object') {
                            search(val, depth + 1);
                        }
                    } catch (e) {}
                }
            }
            
            search(rootNode);
            if (urls.length > 0) {
                const directUrl = urls.find(u => u.includes('douyinvod.com')) || urls[0];
                const cleanUrl = directUrl.replace("playwm", "play");
                const title = document.title.replace(/\s*-\s*抖音$/, '').replace(/\s*-\s*Douyin$/, '').trim();
                return JSON.stringify({ title, url: cleanUrl });
            }
            return "";
        })()
    "#;

    // Loop and wait for the React Fiber tree to be initialized with play URLs
    let mut video_url = String::new();
    let mut video_title = String::new();
    
    for _ in 0..20 {
        if let Ok(value) = tab.evaluate(js_code, false) {
            if let Some(serde_json::Value::String(json_str)) = value.value {
                if !json_str.is_empty() {
                    if let Ok(map) = serde_json::from_str::<serde_json::Map<String, serde_json::Value>>(&json_str) {
                        let u = map.get("url").and_then(|v| v.as_str()).unwrap_or("");
                        let t = map.get("title").and_then(|v| v.as_str()).unwrap_or("");
                        if !u.is_empty() {
                            video_url = u.to_string();
                            video_title = t.to_string();
                            break;
                        }
                    }
                }
            }
        }
        std::thread::sleep(std::time::Duration::from_millis(500));
    }

    if video_url.is_empty() {
        eprintln!("Failed to find video URL");
        std::process::exit(1);
    } else {
        // Ensure the URL starts with https (sometimes it is protocol-relative like //aweme...)
        let mut final_url = video_url;
        if final_url.starts_with("//") {
            final_url = format!("https:{}", final_url);
        }
        let final_title = if video_title.is_empty() {
            "douyin_video".to_string()
        } else {
            video_title
        };
        println!("{}", final_title);
        println!("{}", final_url);
    }

    Ok(())
}
