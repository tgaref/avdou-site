mod utils;

use anyhow::Result;

#[macro_use]
extern crate avdou;

use avdou::{
    context::Variables,
    route::{id_route, nice_route, set_extension},
    rules::{expand_shortcodes_compiler, pandoc_markdown_compiler, Copy, Rule},
    Mine, Site, VarsExt,
};

use chrono::prelude::*;
use utils::{section_shortcodes, site_shortcodes};

pub fn setup(prefix: String) -> Result<Site> {
    let ctx = main_ctx(prefix);
    let my_shortcodes = site_shortcodes();
    let sectioncode = section_shortcodes();
    // Define site

    let site = site! {
        site_dir!("/home/tgaref/www/avdou-site");
        public_dir!("public");
        load_templates!("templates");
        rule!(
            pattern!(&["content/teaching/**/*.md"]);
            compiler!(expand_shortcodes_compiler(my_shortcodes.clone()));
            compiler!(pandoc_markdown_compiler());
            ctx!(ctx.clone());
            template!("course.html");
            route!(nice_route);
        );
        rule!(
            pattern!(&["content/activities/**/*.md"]);
            compiler!(pandoc_markdown_compiler());
            ctx!(ctx.clone());
            template!("section.html");
            route!(set_extension("html"));
        );
        rule!(
            pattern!(&["content/*.md"]);
            compiler!(expand_shortcodes_compiler(my_shortcodes));
            compiler!(pandoc_markdown_compiler());
            ctx!(ctx.clone());
            template!("section.html");
            route!(nice_route);
        );
        rule!(
            pattern!(&["/index.md"]);
            compiler!(pandoc_markdown_compiler());
            ctx!(ctx.clone());
            template!("welcome.html");
            route!(set_extension("html"));
        );
        rule!(
            pattern!(&["content/activities/cryptostudygroup/*.md"]);
            compiler!(expand_shortcodes_compiler(sectioncode));
            compiler!(pandoc_markdown_compiler());
            ctx!(ctx.clone());
            template!("study.html");
            route!(nice_route);
        );
        rule!(
            pattern!(&["content/activities/cryptostudygroup/*.html"]);
            getmetadata!(false);
            ctx!(ctx.clone());
            template!("slides-base.html");
            route!(id_route);
        );
        copy!(
            pattern!(&["content/teaching/**/*", "!content/teaching/**/*.md"]);
            route!(id_route);
        );
        copy!(
            pattern!(&["content/activities/**/*", "!content/activities/**/*.md"]);
            route!(id_route);
        );
        copy!(
            pattern!(&["css/*"]);
            route!(id_route);
        );
        copy!(
            pattern!(&["content/static/**/*"]);
            route!(id_route);
        );
    };
    Ok(site)
}

pub fn builder_setup(prefix: String) -> Result<Site> {
    let my_shortcodes = site_shortcodes();
    let sectioncode = section_shortcodes();
    let ctx = main_ctx(prefix);

    // Example of a Mine
    let _mine = mine!(
    pattern!(&["*.md"]);
    miner!(|_doc| {Variables::new()});
    );

    // Mine with builder pattern
    let _mine2 = Mine::new()
        .pattern(&["*.md"])
        .miner(|_doc| Variables::new());

    // Define site
    let site = Site::new()
        .site_dir("/home/tgaref/www/avdou-site")
        .public_dir("public")
        .load_templates("templates")
        .rule(
            Rule::new()
                .pattern(&["content/teaching/**/*.md"])
                .compiler(expand_shortcodes_compiler(my_shortcodes))
                .compiler(pandoc_markdown_compiler())
                .context(ctx.clone())
                .template("course.html")
                .route(nice_route),
        )
        .rule(
            Rule::new()
                .pattern(&["content/activities/**/*.md"])
                .compiler(pandoc_markdown_compiler())
                .context(ctx.clone())
                .template("section.html")
                .route(set_extension("html")),
        )
        .rule(
            Rule::new()
                .pattern(&["content/*.md"])
                .compiler(pandoc_markdown_compiler())
                .context(ctx.clone())
                .template("section.html")
                .route(nice_route),
        )
        .rule(
            Rule::new()
                .pattern(&["/index.md"])
                .compiler(pandoc_markdown_compiler())
                .context(ctx.clone())
                .template("welcome.html")
                .route(set_extension("html")),
        )
        .rule(
            Rule::new()
                .pattern(&["content/activities/cryptostudygroup/*.md"])
                .compiler(expand_shortcodes_compiler(sectioncode))
                .compiler(pandoc_markdown_compiler())
                .context(ctx.clone())
                .template("study.html")
                .route(nice_route),
        )
        .rule(
            Rule::new()
                .pattern(&["content/activities/cryptostudygroup/*.html"])
                .getmetadata(false)
                .context(ctx.clone())
                .template("slides-base.html")
                .route(id_route),
        )
        .copy(
            Copy::new()
                .pattern(&["content/teaching/**/*", "!content/teaching/**/*.md"])
                .route(id_route),
        )
        .copy(
            Copy::new()
                .pattern(&["content/activities/**/*", "!content/activities/**/*.md"])
                .route(id_route),
        )
        .copy(Copy::new().pattern(&["css/*"]).route(id_route))
        .copy(
            Copy::new()
                .pattern(&["content/static/**/*"])
                .route(id_route),
        );

    Ok(site)
}

fn main_ctx(prefix: String) -> Variables {
    let local: DateTime<Local> = Local::now();
    let local_time = local.format("%Y-%m-%d").to_string();
    Variables::new()
        .var("time", local_time)
        .var("prefix", prefix)
}

fn _alternative_ctx(prefix: String) -> Variables {
    let local: DateTime<Local> = Local::now();
    let local_time = local.format("%Y-%m-%d").to_string();
    variables!(
        "time" => local_time,
        "topics" => prefix
    )
}
