use crate::{cli::RefileArgs, config::Userconfig, io::get_all_tags, orgtree::Orgtree};
use grep::{
    matcher::Matcher,
    regex::RegexMatcher,
    searcher::{Searcher, sinks::UTF8},
};
use rayon::iter::{IntoParallelRefIterator, ParallelIterator};
use std::{fs::File, process::exit};

/// This function returns the refiled files in form of a string.
/// The `write_refiled_file` in the `io` module will then take care of writing it to a file.
pub fn refile(args: &RefileArgs, mut cfg: Userconfig) -> String {
    let tags: Vec<String> = match get_all_tags(&mut cfg) {
        None => {
            eprintln!("Could not get any tags");
            exit(1)
        }
        Some(tags) => {
            let pattern: RegexMatcher = match RegexMatcher::new(&args.pattern) {
                Ok(matcher) => matcher,
                Err(_) => {
                    eprintln!("The provided pattern is possibly malformed");
                    exit(1)
                }
            };

            tags.par_iter()
                .filter(|tag| match pattern.is_match(tag.as_bytes()) {
                    Ok(match_result) => match_result,
                    Err(e) => {
                        eprintln!("{e}");
                        exit(1)
                    }
                })
                .map(|tag| tag.to_owned())
                .collect()
        }
    };

    let pattern_to_search = format!(":({}):", tags.join("|"));

    let files_to_search: Vec<String> =
        cfg.get_files_to_search(args.include.clone(), args.exclude.clone());

    let mut matches_from_all_files: Vec<(String, Vec<usize>)> = vec![];

    for file in files_to_search {
        let file_contents = match File::open(format!("{}{}", cfg.org_directory, &file)) {
            Ok(contents) => contents,
            Err(e) => {
                eprintln!("{e}: Could not open file named {file}");
                exit(1)
            }
        };

        let matcher = match RegexMatcher::new(&pattern_to_search) {
            Ok(matecher) => matecher,
            Err(_) => {
                eprintln!("Your regex pattern is possibly malformed");
                exit(1)
            }
        };

        let mut matching_lines: Vec<usize> = vec![];

        let _ = Searcher::new().search_file(
            matcher,
            &file_contents,
            UTF8(|linenr, _| {
                matching_lines.push(linenr as usize);
                Ok(true)
            }),
        );

        if !matching_lines.is_empty() {
            matches_from_all_files.push((file, matching_lines));
        }
    }

    if matches_from_all_files.is_empty() {
        eprintln!("No results for pattern \"{}\"!", pattern_to_search);
        exit(1)
    }

    let mut org_trees: Vec<Orgtree> = vec![];

    for entry in matches_from_all_files {
        for line_nr in entry.1 {
            let mut ot = Orgtree {
                file_name: entry.0.clone(),
                line_nr,
                lines: vec![],
            };

            crate::orgtree::get_lines(&cfg, &mut ot);
            org_trees.push(ot);
        }
    }

    // BUILD THE BUFFER
    let mut str_buf = string_builder::Builder::default();
    let mut current_headline = org_trees[0].file_name.clone();

    str_buf.append("* ");
    str_buf.append(current_headline.clone());
    str_buf.append("\n");

    for org_tree in org_trees {
        // Create the headline
        if org_tree.file_name != current_headline {
            current_headline = org_tree.file_name.clone();
            str_buf.append("* ");
            str_buf.append(current_headline.clone());
            str_buf.append("\n");
        }

        // Append the remaining lines
        // str_buf.append(org_tree.lines.join("\n"));
        for line in org_tree.lines {
            str_buf.append(line);
            str_buf.append("\n");
        }
    }

    match str_buf.string() {
        Ok(str_buf) => str_buf,
        Err(e) => {
            eprintln!("{e}: A problem occured getting the contents of your refile file");
            exit(1)
        }
    }
}
