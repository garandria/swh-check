use swh_graph_stdlib::*;
use swh_graph::NodeType;
use swh_graph::*;
use swh_graph::graph::*;
use anyhow::Result;
use clap::Parser;
use std::path::PathBuf;
use env_logger::Env;
use log::info;
use std::fs::File;
use std::io::{BufRead, BufReader};
use std::result::Result::Ok;
use rayon::prelude::*;


#[derive(Parser)]
#[command(about, long_about = None)]
struct Cli {
    #[arg(short, long)]
    graph: String,

    #[arg(short, long)]
    input: String,
}


fn main() -> Result<()> {

    let cli = Cli::parse();
    let gpath = PathBuf::from(&cli.graph);
    env_logger::Builder::from_env(Env::default().default_filter_or("info")).init();

    info!("Loading graph {}", &cli.graph);
    let graph = graph::load_full::<mph::DynMphf>(gpath).expect("Could not load graph");
    let props = graph.properties();

    info!("Loading input {}", &cli.input);
    let ifile = File::open(&cli.input).expect("Could not load input");
    let ireader = BufReader::new(ifile);
    let urls: Vec<String> = ireader
	.lines()
	.filter_map(Result::ok)
	.collect();

    info!("Collecting origins");
    let origins: Vec<String> = (0..graph.num_nodes())
	.into_par_iter()
	.filter(|&node| props.node_type(node) == NodeType::Origin)
	.filter_map(|node| {
            props.message(node)
                .as_ref().and_then(|bytes| std::str::from_utf8(bytes).ok())
                .map(|url| url.to_string())
        })
	.collect();

    for url in urls {
	if origins.contains(&url) {
	    println!("{}", url.to_string());
	}
    }

    Ok(())
}
