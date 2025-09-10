use anyhow::Result;
use avdou::{
    copy_file_compiler, expand_shortcodes_compiler, pandoc_markdown_compiler, Rule, Site, Variables,
};
use serde_yaml::Value;

use avdou_site::site_shortcodes;

fn main() -> Result<()> {
    let mut site = Site::new(
        "/home/tgaref/www/avdou-site",
        "/home/tgaref/www/avdou-site/public",
    )?;
    let my_shortcodes = site_shortcodes();
    let mut ctx = Variables::new();
    ctx.insert("date".to_string(), Value::String("today".to_string()));

    // Add rules
    site = site
        .load_templates("templates")
        .rule(
            Rule::load_text(&["content/teaching/**/*.md"])
                .compiler(expand_shortcodes_compiler(my_shortcodes))
                .compiler(pandoc_markdown_compiler())
                .template("course.html", Variables::new())
                .route("{path}/{slug}/index.html"),
        )
        .rule(
            Rule::load_text(&["content/activities/**/*.md"])
                .compiler(pandoc_markdown_compiler())
                .template("section.html", Variables::new())
                .route("{path}/{slug}.html"),
        )
        .rule(
            Rule::load_text(&["content/*.md"])
                .compiler(pandoc_markdown_compiler())
                .template("section.html", Variables::new())
                .route("{path}/{slug}/index.html"),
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
            Rule::load_text(&["content/index.md"])
                .compiler(pandoc_markdown_compiler())
                .template("index.html", ctx)
                .route("index.html"),
        )
        .rule(
            Rule::load_bytes(&["content/static/**/*"])
                .compiler(copy_file_compiler())
                .route("{path}/{filename}"),
        );

    site.build()?;
    site.serve(8000, "public")
}
