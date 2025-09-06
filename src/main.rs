use anyhow::Result;
use avdou::{copy_file_compiler, pandoc_markdown_compiler, Rule, Site, Variables};
use serde_yaml::Value;

fn main() -> Result<()> {
    let mut site = Site::new("content", "public")?;

    let mut ctx = Variables::new();
    ctx.insert("date".to_string(), Value::String("today".to_string()));

    // Add rules
    site = site
        .load_templates("templates")
        .rule(
            Rule::new("posts/*.md")
                .compiler(pandoc_markdown_compiler)
                .template("post.html", Variables::new())
                .route("posts/{slug}/index.html"),
        )
        .rule(
            Rule::new("index.md")
                .compiler(pandoc_markdown_compiler)
                .template("index.html", ctx)
                .route("index.html"),
        )
        .rule(
            Rule::new("posts/!(*.md)")
                .compiler(copy_file_compiler)
                .route("posts/{filename}"),
        );

    site.build()?;
    site.serve()
}
