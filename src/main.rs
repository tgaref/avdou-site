use anyhow::Result;
use avdou_site::setup;
use clap::{Arg, Command};

enum Cmd {
    Clean,
    Build,
    Watch,
}

struct Options {
    cmd: Cmd,
    port: u16,
    prefix: String,
}

fn main() -> Result<()> {
    let cmd = Command::new("avdou_site")
        .version("0.1.0")
        .author("Theo Garefalakis")
        .about("A simple static site generator")
        .subcommand(Command::new("clean").about("Remove generated files"))
        .subcommand(
            Command::new("build").about("Build the site").arg(
                Arg::new("prefix")
                    .long("pref")
                    .help("Prefix to absolute paths in links")
                    .value_parser(clap::value_parser!(String))
                    .default_value(""),
            ),
        )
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
                )
                .arg(
                    Arg::new("prefix")
                        .long("pref")
                        .help("Prefix to absolute paths in links")
                        .value_parser(clap::value_parser!(String))
                        .default_value(""),
                ),
        )
        .get_matches();

    let opts = match cmd.subcommand() {
        Some(("clean", _)) => Options {
            cmd: Cmd::Clean,
            port: 0, // not used
            prefix: "".to_string(),
        },
        Some(("build", sub_m)) => Options {
            cmd: Cmd::Build,
            port: 0, // not used
            prefix: sub_m
                .get_one::<String>("prefix")
                .cloned()
                .unwrap_or_default(),
        },
        Some(("watch", sub_m)) => Options {
            cmd: Cmd::Watch,
            port: *sub_m.get_one::<u16>("port").unwrap_or(&8000),
            prefix: sub_m
                .get_one::<String>("prefix")
                .cloned()
                .unwrap_or_default(),
        },
        _ => {
            eprintln!("No valid subcommand provided. Use --help for usage.");
            std::process::exit(1);
        }
    };

    let mut site = setup(opts.prefix).unwrap();

    // Now you can use your Options cleanly
    match opts.cmd {
        Cmd::Clean => {
            println!("Cleaning site...");
            site.clean()
        }
        Cmd::Build => {
            println!("Building site...");
            site.build()
        }
        Cmd::Watch => {
            println!("Watching and serving at http://localhost:{}...", opts.port);
            site.build()?;
            site.serve(opts.port)
        }
    }
}
