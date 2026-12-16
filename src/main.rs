use std::{env, error::Error, path::Path};
use std::ffi::OsString;
use wacksy::WACZ;
fn main() -> Result<(), Box<dyn Error>> {
    let raw_args: Vec<OsString> = env::args_os().skip(1).collect();

    // This argument parsing is very gnarly and
    // could be refactored to be easier to read
    let output_path = raw_args
        .windows(2)
        .find(|w| w[0] == "--output")
        .map_or_else(|| "output.wacz".into(), |w| w[1].clone());

    let mut skip_next = false;

    let warc_args: Vec<&OsString> = raw_args
        .iter()
        .filter(|flag| {
            if skip_next {
                skip_next = false;
                return false;
            }
            if *flag == "--output" {
                skip_next = true;
                return false;
            }
            return true;
        })
        .collect();

    // This is bad argument parsing
    if *warc_args[0] == "--version" {
        let wacksy_version = env!("CARGO_PKG_VERSION");
        println!("{wacksy_version}");
        return Ok(())
    } else if warc_args.is_empty() {
        // This also returns a WarcFileError, which is wrong
        eprintln!("Usage: wacksy <file.warc.gz> [--output out.wacz]");
    }

    // Map arguments to Path types
    let warc_file_paths: Vec<&Path> = warc_args.iter().map(Path::new).collect();
    let wacz_object = WACZ::from_files(&warc_file_paths)?;
    let zipped_wacz: Vec<u8> = wacz_object.as_zip_archive()?;
    std::fs::write(&output_path, zipped_wacz)?;
    return Ok(());
}
