use clap::Parser;
use reqwest::blocking::Client;
use scraper::{Html, Selector};
use serde_json::Value;
use std::{error::Error};
use url::Url;

#[derive(Parser, Debug)]
#[command(version, about, long_about = None)]
pub struct Args {
    #[arg(short, long)]
    pub problem: String,
    #[arg(short, long, default_value = ".")]
    pub dir: String
}

pub struct Crawler {
    client: Client,
    base_url: String,
    markdown_sel: String,
}

impl Crawler {
    pub fn new() -> Self {
        Self {
            client: Client::new(),
            base_url: "https://www.luogu.com.cn/problem/".to_string(),
            markdown_sel: "script[id=\"lentille-context\"]".to_string(),
        }
    }

    pub fn crawl(&self, problem: &str) -> Result<String, Box<dyn Error>> {
        let url_str = self.base_url.clone() + problem;
        let url = Url::parse(&url_str)?;
        let text = self.client.get(url).send()?.text()?;

        let document = Html::parse_document(&text);
        let content_sel = Selector::parse(&self.markdown_sel).unwrap();

        let content_result = document.select(&content_sel).next();
        let content = content_result.ok_or("无法在页面中找到核心数据标签")?;
        let json_text = content.text().collect::<String>();

        let root: Value = serde_json::from_str(&json_text)?;
        let problem_data = &root["data"]["problem"];

        if problem_data.is_null() {
            return Err("未能在 JSON 中找到题目数据，可能题目不存在或洛谷接口变动".into());
        }

        let title_name = problem_data["name"].as_str().unwrap_or("");
        let background = problem_data["contenu"]["background"].as_str().unwrap_or("");
        let description = problem_data["contenu"]["description"]
            .as_str()
            .unwrap_or("");
        let format_i = problem_data["contenu"]["formatI"].as_str().unwrap_or("");
        let format_o = problem_data["contenu"]["formatO"].as_str().unwrap_or("");
        let hint = problem_data["contenu"]["hint"].as_str().unwrap_or("");

        let mut md = String::new();
        md.push_str(&format!("# {} {}\n\n", problem, title_name));

        if !background.is_empty() {
            md.push_str(&format!("## 题目背景\n\n{}\n\n", background));
        }
        if !description.is_empty() {
            md.push_str(&format!("## 题目描述\n\n{}\n\n", description));
        }
        if !format_i.is_empty() && format_i != "无" {
            md.push_str(&format!("## 输入格式\n\n{}\n\n", format_i));
        }
        if !format_o.is_empty() {
            md.push_str(&format!("## 输出格式\n\n{}\n\n", format_o));
        }

        if let Some(samples) = problem_data["samples"].as_array() {
            for (idx, sample) in samples.iter().enumerate() {
                md.push_str("## 输入输出样例\n\n");

                if let Some(input) = sample.get(0).and_then(|v| v.as_str()) {
                    md.push_str(&format!("### 输入 #{}\n\n```\n{}\n```\n\n", idx + 1, input));
                }
                if let Some(output) = sample.get(1).and_then(|v| v.as_str()) {
                    md.push_str(&format!(
                        "### 输出 #{}\n\n```\n{}\n```\n\n",
                        idx + 1,
                        output
                    ));
                }
            }
        }

        if !hint.is_empty() {
            md.push_str(&format!("## 说明/提示\n\n{}", hint));
        }
        let final_md = md.replace("\u{00a0}", " ");

        Ok(final_md.trim().to_string())
    }
}

pub fn run(args: Args) -> Result<(), Box<dyn Error>> {
    let crawler = Crawler::new();
    write_to_file(&crawler, &args.problem.to_uppercase(), &args.dir.to_uppercase())?;
    Ok(())
}

pub fn write_to_file(crawler: &Crawler, problem: &str, dir: &str) -> Result<(), Box<dyn Error>> {
    let content = crawler.crawl(problem)?;
    let problem_lower = problem.to_lowercase();
    let dir_path = format!("{}/{}", dir, problem_lower);
    let readme_file_path = format!("{}/README.md", dir_path);
    let cpp_file_path = format!("{}/{}.cpp", dir_path, problem_lower);
    
    std::fs::create_dir(dir_path)?;
    std::fs::write(readme_file_path, content)?;
    std::fs::write(cpp_file_path, "")?;
    Ok(())
}
