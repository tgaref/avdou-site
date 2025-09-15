use anyhow::Result;
use avdou::{
    copy_file_compiler, expand_shortcodes_compiler, pandoc_markdown_compiler, Rule, Site, Variables,
};
use avdou_site::site_shortcodes;
use chrono::prelude::*;
use serde_yaml::Value;

fn main() -> Result<()> {
    let mut site = Site::new(
        "/home/tgaref/www/avdou-site",
        "/home/tgaref/www/avdou-site/public",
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

    site.build()?;
    site.serve(8000, "public")
}
