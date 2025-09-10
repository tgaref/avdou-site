use avdou::{Shortcode, SomeShortcode};

pub fn site_shortcodes() -> Vec<SomeShortcode> {
    vec![
        SomeShortcode::new::<CalendarItem>(),
        // Add more shortcodes here as you define them
        // SomeShortcode::new::<OtherShortcode>(),
    ]
}

pub struct CalendarItem {
    date: String,
}

impl Shortcode for CalendarItem {
    fn empty() -> Self {
        CalendarItem {
            date: "".to_string(),
        }
    }

    fn tag(&self) -> String {
        "calitem".to_string()
    }

    fn mkvalue(args: &[String]) -> Self {
        CalendarItem {
            date: args[0].to_string(),
        }
    }

    fn render_shortcode(&self, content: &str) -> String {
        format!(
            "\n~~~{{=html}}\n<div class=\"box calendar-entry\"><p> <div x-data=\"{{ open: false }}\">\n<a @click=\"open = ! open\">\n<strong>{}</strong>\n</a>\n<br><br>\n<div x-show=\"open\">\n~~~\n {}\n~~~{{=html}}\n</div>\n</div>\n</p></div>\n~~~\n",
            self.date, content
        )
    }
}
