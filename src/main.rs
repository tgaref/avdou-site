use anyhow::Result;
use avdou::{
    copy_file_compiler, expand_shortcodes_compiler, pandoc_markdown_compiler, Rule, Site, Variables,
};
use avdou_site::site_shortcodes;
use chrono::prelude::*;
use clap::{Arg, Command};
use serde_yaml::Value;
use std::fs;
use std::path::Path;

fn main() -> Result<()> {
    let site_dir = "/home/tgaref/www/avdou-site";
    let site_public_subdir = "public";

    if !Path::new(site_public_subdir).exists() {
        println!("Directory does not exist. Creating: {}", site_public_subdir);
        fs::create_dir_all(site_public_subdir)?; // create all parent directories if needed
    }
    let public = Path::new(site_public_subdir).canonicalize().unwrap();
    let public_dir = public.to_str().unwrap();

    let cmd = Command::new("avdou_site")
        .version("0.1.0")
        .author("Theo Garefalakis")
        .about("A simple static site generator")
        .subcommand(Command::new("clean").about("Remove generated files"))
        .subcommand(Command::new("build").about("Build the site into ./public"))
        .subcommand(
            Command::new("watch")
                .about("Watch files and rebuild on change")
                .arg(
                    Arg::new("port")
                        .short('p')
                        .long("port")
                        .help("Port to serve on")
                        .value_parser(clap::value_parser!(u16))
                        .default_value("8000"),
                ),
        )
        .get_matches();

    match cmd.subcommand() {
        Some(("clean", _sub_m)) => {
            println!("Cleaning...");
            clean(public_dir)
        }
        Some(("build", _sub_m)) => {
            println!("Building site...");
            setup(site_dir, public_dir).unwrap().build()
        }
        Some(("watch", sub_m)) => {
            let port: u16 = *sub_m.get_one::<u16>("port").unwrap();
            println!("Watching and serving at http://localhost:{port}");
            let mut site = setup(site_dir, public_dir).unwrap();
            site.build()?;
            site.serve(port, "public")
        }
        _ => {
            println!("No subcommand was used, try --help");
            Ok(())
        }
    }
}

fn setup(site_dir: &str, public_dir: &str) -> Result<Site> {
    let mut site = Site::new(
        site_dir,   //"/home/tgaref/www/avdou-site",
        public_dir, //"/home/tgaref/www/avdou-site/public",
    )?;
    let my_shortcodes = site_shortcodes();
    let local: DateTime<Local> = Local::now();
    let local_time = local.format("%Y-%m-%d").to_string();
    let mut ctx = Variables::new();
    ctx.insert("time".to_string(), Value::String(local_time));

    // Add rules
    site = site
        .load_templates("templates")
        .rule(
            Rule::load_text(&["content/teaching/**/*.md"])
                .compiler(expand_shortcodes_compiler(my_shortcodes))
                .compiler(pandoc_markdown_compiler())
                .context(ctx.clone())
                .template("course.html")
                .route("{path}/{slug}/index.html"),
        )
        .rule(
            Rule::load_text(&["content/activities/**/*.md"])
                .compiler(pandoc_markdown_compiler())
                .context(ctx.clone())
                .template("section.html")
                .route("{path}/{slug}.html"),
        )
        .rule(
            Rule::load_text(&["content/*.md"])
                .compiler(pandoc_markdown_compiler())
                .context(ctx.clone())
                .template("section.html")
                .route("{path}/{slug}/index.html"),
        )
        .rule(
            Rule::load_text(&["content/index.md"])
                .compiler(pandoc_markdown_compiler())
                .context(ctx.clone())
                .template("index.html")
                .route("index.html"),
        )
        .rule(
            Rule::load_bytes(&["content/teaching/**/*", "!content/teaching/**/*.md"])
                .compiler(copy_file_compiler())
                .route("{path}/{filename}"),
        )
        .rule(
            Rule::load_bytes(&["content/activities/**/*", "!content/activities/**/*.md"])
                .compiler(copy_file_compiler())
                .route("{path}/{filename}"),
        )
        .rule(
            Rule::load_bytes(&["css/*"])
                .compiler(copy_file_compiler())
                .route("css/{filename}"),
        )
        .rule(
            Rule::load_bytes(&["content/static/**/*"])
                .compiler(copy_file_compiler())
                .route("{path}/{filename}"),
        );

    Ok(site)
}

fn clean(path: &str) -> Result<()> {
    let dir_path = Path::new(path);

    // Attempt to remove the directory and its contents
    if dir_path.exists() {
        fs::remove_dir_all(dir_path)?;
        println!(
            "Directory '{}' and its contents removed successfully.",
            dir_path.display()
        );
    } else {
        println!("Directory '{}' does not exist.", dir_path.display());
    }

    Ok(())
}
