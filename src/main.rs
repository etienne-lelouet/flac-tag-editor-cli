use metaflac::Tag;
use std::env;

fn main() {
    let args: Vec<String> = env::args().collect();

    let len = args.len();

    if len < 2 {
        eprintln!("Usage: {} <path_to_flac_file>", args[0]);
        return;
    }

    let path = &args[1];

    let tags = Tag::read_from_path(path).unwrap();
    for (key, value) in tags.vorbis_comments().unwrap().comments.iter() {
        println!("{}: {:#?}", key, value);
    }
}
