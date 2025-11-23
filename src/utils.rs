use avdou::Shortcode;

pub fn site_shortcodes() -> Vec<Shortcode> {
    vec![
        Shortcode {
            tag: "calitem",
            render: render_calitem,
        },
        Shortcode {
            tag: "pubitem",
            render: render_pubitem,
        },
    ]
}

pub fn section_shortcodes() -> Vec<Shortcode> {
    vec![Shortcode {
        tag: "sectionitem",
        render: render_sectionitem,
    }]
}

pub fn render_calitem(args: &[String]) -> String {
    format!(
        "\n~~~{{=html}}\n<div class=\"box calendar-entry\"><p> <div x-data=\"{{ open: false }}\">\n<a @click=\"open = ! open\">\n<strong>{}</strong>\n</a>\n<br><br>\n<div x-show=\"open\">\n~~~\n {}\n~~~{{=html}}\n</div>\n</div>\n</p></div>\n~~~\n",
        args[0], args[1]
    )
}

pub fn render_sectionitem(args: &[String]) -> String {
    format!(
        "\n~~~{{=html}}\n<div class=\"box calendar-entry\"><p> <div x-data=\"{{ open: false }}\">\n<a @click=\"open = ! open\">\n<h{}>{}</h{}>\n</a>\n<div x-show=\"open\">\n~~~\n {}\n~~~{{=html}}\n</div>\n</div>\n</p></div>\n~~~\n",
        args[0], args[1], args[0], args[2]
    )
}

pub fn render_pubitem(args: &[String]) -> String {
    if args.len() == 4 {
        format!(
            "\n<div class=\"cell\">\n {}\n<br/>\n {}\n<br/>\n {}\n<br/>\n {}\n<br><br>\n</div>\n",
            args[0], args[1], args[2], args[3]
        )
    } else if args.len() == 3 {
        format!(
            "\n<div class=\"cell\">\n {}\n<br/>\n {}\n<br/>\n {}\n<br><br>\n</div>\n",
            args[0], args[1], args[2]
        )
    } else {
        panic!(
            "pubitem accepts 3 or 4 arguments. Received {:?}",
            args.len()
        )
    }
}
