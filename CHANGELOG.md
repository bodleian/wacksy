# Changelog

All notable changes to this project will be documented in this file.

The format is based on [Keep a Changelog](https://keepachangelog.com/en/1.0.0/),
and this project (loosely) adheres to [Semantic Versioning](https://semver.org/spec/v2.0.0.html).

## [Unreleased]

## [0.5.0](https://github.com/bodleian/wacksy/compare/v0.4.3..0.5.0) - 2026-12-18

The main thing in this release is a simplification and enhancement of the release process itself.
Previous releases involved a fairly stressful game of 'will it build?' which you can see from the hasty spattering of patch versions accompanying every minor release.
If all goes well on this one, I can hit go just before getting on a plane for a relaxing winter holiday in Tenerife.

This release includes builds for the following targets:

- GNU/Linux x86 with GCC
- GNU/Linux ARM with GCC
- MacOS x86
- MacOS ARM
- Windows x86
- Windows ARM

### Added

I added a version number flag to the CLI, which you can use with `--version`.
This isn't documented properly yet.
The argument parsing code is not very well structured, and could do with some refactoring.

### Dependencies

I [updated the dev-dependency](https://github.com/bodleian/wacksy/commit/1cc86903010046c7147a993a43e96a09870a431e) on [serde-json](https://crates.io/crates/serde_json) to 1.0.157,
spurned into action by several
[alarming](https://rustsec.org/advisories/RUSTSEC-2026-0650)
[RUSTSEC](https://rustsec.org/advisories/RUSTSEC-2026-0659)
[advisories](https://rustsec.org/advisories/RUSTSEC-2026-0649) which I received around 6:30 on a Saturday morning.
Thankfully this was not actually a security problem, just a dependency resolution issue.

### Other

I removed Cargo shear ([#119](https://github.com/bodleian/wacksy/issues/119)),
because this check is now more or less integrated into Cargo itself.

The time parsing code has been refactored so as to parse an entire timestamp in one go,
returning either success or failure on the whole thing.
This is conceptually neater than incremental errors on each part of the timestamp.

I also decided to [store months as a non-zero integer](https://github.com/bodleian/wacksy/issues/115).
After all, months can only be numbers 1-12, so this is an obvious optimisation.
I'm less enthusiastic about this now because it makes the datetime struct more difficult to handle.
The extra hassle probably outweighs the benefits,
there's no functional difference for users,
and I'll probably revert this change in future.

## [0.4.3](https://github.com/bodleian/wacksy/compare/v0.3.4..v0.4.3) - 2026-09-05

The main thing in this release is I wrote a custom datetime formatter in `src/time.rs` to replace the Chrono library. Chrono was only used in two places and it felt wasteful to vendor the [timezone database](https://crates.io/crates/iana-time-zone) considering I only need timestamps in UTC. This reduces the (GNU/Linux x86) binary size by 7%, and removing one more dependency makes this slightly more portable. Without measuring anything, it's very likely my datetime calculation is slower than chrono. It was fun to write though.
Thanks to @satlank for giving me an example to adapt here.

### Dependencies

- Removed chrono ([#107](https://github.com/bodleian/wacksy/pull/107) and [#111](https://github.com/bodleian/wacksy/pull/111)).
- Updated rawzip to 0.5.1 ([#108](https://github.com/bodleian/wacksy/pull/108)), and as part of that I removed the option to use deflate compression on the WACZ. The spec is very clear that already-compressed assets should not be re-compressed, which is sensible, and I've not yet thought about how best to compress the indexes. Removing all compression from the zip makes things simpler for now.

### Other

- Bumped MSRV to 1.88.
- Added a [Cargo shear](https://github.com/boshen/cargo-shear) check to the auditing job on the CI pipeline, which identified serde as an unnecessary dev dependency.
- Very minor CI optimisation with Cargo audit. Since audit just needs the Cargo manifest and lockfile, we now do a sparse git checkout for only those two files.

The release process is still very fragile, so this release probably won't be accompanied by a full set of binaries for every platform.

## [0.3.4](https://github.com/bodleian/wacksy/compare/v0.3.2...v0.3.4) - 2026-06-06

This release includes binaries for a lot of platforms, but very importantly **I have not systematically tested Wacksy on any platform other than Ubuntu ARM 24.04**.
If you do try wacksy out on FreeBSD or MacOS or something and it works, that's cool, please let me know!

## [0.3.2](https://github.com/bodleian/wacksy/compare/v0.2.0...v0.3.2) - 2026-06-06

This release adds a new feature: writing multiple WARC files into one collection ([#84](https://github.com/bodleian/wacksy/pull/84)). The singular `WACZ::from_file()` function is now joined by `WACZ::from_files()`. Multi-file collections can be created on the command line by listing WARC files, then the output WACZ filename prepended by `--output`.

This feature was contributed by @jamesdbaker. Thank you!

Indexing multiple WARCs ended up creating a datapackage which did not pass frictionless data validation, because each datapackage resource did not have a unique name ([#88](https://github.com/bodleian/wacksy/issues/88)). I've partly resolved this by passing through the filename to the name field. This is not an ideal solution though, because while file _paths_ are unique, you might have multiple same-named files in different folders. Should that scenario result in an error? I'm open to suggestions on better ways to handle this.

### Dependencies

I updated the sha2 crate to version 0.11 ([#87](https://github.com/bodleian/wacksy/issues/87)), and this newer version removed the trait for formatting hashes as hex strings.
So, I have _added_ the [base16ct](https://docs.rs/base16ct/latest/base16ct/) crate as a new dependency to do the formatting.

### Development

At the end of 2025 my contract at the Bodleian ended and I got a new job at a different organisation.
I've removed my Oxford University affiliation from the citation file.
I am continuing to maintain this as a volunteer effort, but with limited free time in the evenings.
Last year I was doing releases every month; this year development is much slower.

### Other Changes

- Tests pass on Windows now, again thanks to James.
- The link to the Oxford University logo on docs.rs was broken, and now updated ([#93](https://github.com/bodleian/wacksy/issues/93)). I should check this link as part of CI runs.
- Various style changes. I'm aware that the indexer in particular is due some refactoring and I've left some todo comments in the code.

## [0.2.0](https://github.com/bodleian/wacksy/compare/v0.1.3...v0.2.0) - 2025-11-20

The main thing in this release is a rewrite of the WARC parser/indexer ([#70](https://github.com/bodleian/wacksy/pull/70)). The rewrite was motivated by a need to correctly find the byte offset of a WARC record in a gzip archive, which I couldn't do with the `WarcReader` trait. In order to find the offset of a record _before decompression_ I need to keep track of the underlying reader, and once I'd gone down that road it turned out far easier to just carry on writing a parser.

I copied the basic [line-by-line pattern](https://github.com/jedireza/warc/blob/31235a29c7e277577b23648428232326144ecf48/src/warc_reader.rs#L96-L112) (with proper attribution) from the `warc` library. A nice feature of the WARC format is that the headers follow the same format as HTTP, so the `process_headers` function can deal with both WARC and HTTP headers.

The WACZ files produced here are compatible with [replayweb](https://github.com/webrecorder/replayweb.page), which wasn't the case for the last few releases. You can consider it 'functionally complete'.

### Caveats

As a caveat, the new indexer is pretty raw; no proper error handling, leaky functions all over, all just thrown together in one file. A lot of the documentation is now gone and has to be rewritten. My goal was to get up to a minimum working example as quickly as possible, and now there's a bit of tidying up to do.

### Security

Fixed [a minor security flaw](https://rustsec.org/advisories/RUSTSEC-2024-0377.html) in `lexical-core`, because it's no longer present in the dependency tree.

### Dependencies

As a happy outcome of rewriting the indexer, I was able to remove the following dependencies: 

- [httparse](https://crates.io/crates/httparse)
- [libflate](https://crates.io/crates/libflate)
- [serde](https://crates.io/crates/serde) (although this is still required as a dev dependency)
- [serde_json](https://crates.io/crates/serde_json) (still a dev dependency, as above)
- [url](https://crates.io/crates/url)
- [warc](https://crates.io/crates/warc)

And, I added the following dependencies:

- [flate2](https://crates.io/crates/flate2)

With a much reduced set of dependencies, an example binary produced from this library is only 517 kilobytes. Less than [most web pages](https://httparchive.org/reports/page-weight?lens=top1m&start=2025_01_01&end=2025_11_01&view=list)!

This more dependency-light software is also easier to package, which will be useful as in future I would like to get this all packaged up for Debian.

### Other

Changed the release process, as of this release. I'm no longer using release PRs with the next release on a separate branch, as the last few times I've accidentally released without a changelog.

## [0.1.3](https://github.com/bodleian/wacksy/compare/v0.1.2...v0.1.3) - 2025-10-31

After reading about the [Lean Crate Initiative](https://github.com/the-lean-crate/criner), I edited the Cargo manifest to [include](https://doc.rust-lang.org/cargo/reference/manifest.html#the-exclude-and-include-fields) only the files necessary for building the crate when publishing.

Added a small function to read the Gzip [magic number](https://thuc.space/posts/gzip/) (`0x1f0x8b`) at the beginning of the file, to check whether or not it's a Gzip archive. This is going to be part of a bigger rewrite of the WARC reading code which I'm working on in a branch.

### Dependencies

Motivated by easy performance wins, I've been looking at the dependencies of this library.

- Remove [surt-rs](https://github.com/mijho/surt-rs) and replace it with the original simplified surt creating function. This effectively reverts commit 15d73c950dcf613fac19f4b8c251ddbfad2c1839. My main motivation for this was that surt-rs relies on the [regex](https://github.com/rust-lang/regex) library, which made up about half of the size of the library. I might revisit this decision in future, with some tweaks to surt-rs.
- Remove [short UUIDs](https://github.com/radim10/short-uuid) used for page identifiers, and replace them with a simple incrementing counter. Much like the above, this cut out some complexity and eliminated unnecessary code at no real cost.

## [0.1.1](https://github.com/bodleian/wacksy/compare/v0.1.0...v0.1.1) - 2025-09-30

This first minor release includes a new API, made up of two functions:

1. `from_file()` takes a WARC file, indexes it and produces a structured representation of a WACZ object.
2. `as_zip_archive()` takes that structured representation and writes it out to a zip archive.

> [!NOTE]
> Despite the more serious commitment to a stable API in this version, this library is still not ready for professional use. I'm still not sure the indexer is correctly calculating the byte offset of each record in the WARC file. Output WACZes do not replay properly with [ReplayWeb.page](https://replayweb.page/).

I've been trying to model the construction pattern to fit the conditions of the format. For example, all the resources in a collection must be defined in the datapackage, or a page record cannot be created without a matching CDX record. These conditions should be satisfied by a carefully ordered process, with each step flowing logically into the next. The indexer and the new API were (re)written with this goal in mind.

### Pages.jsonl

Each page listed in pages.jsonl now gets assigned a short uuid, I am [not sure if this is necessary](https://github.com/webrecorder/specs/issues/167), but without an id the page records don't pass validation against the [frictionless datapackage schema](https://specs.frictionlessdata.io/schemas/data-package.json).
The pages file also includes a header line in the form `{"format":"json-pages-1.0","id":"pages","title":"All Pages"}"`.

### Unit test coverage and JSON schemas

I've converted most of the integration tests into unit tests, and where possible replaced string comparison with validation against a JSON Schema.
Serialisation of values to JSON still feels too ✨magical✨ to me; I don't necessarily want to change any of the code here, but I would like to use serde more _confidently_.

### Fixes

- *(indexer)* move WARC record counter forward by 1 because the iterator enumeration is zero-indexed. Easy mistake.

### Other

- Renamed `zip()` to `as_zip_archive()`, thanks to @anna-hope for [the suggestion](https://github.com/bodleian/wacksy/issues/43#issuecomment-3233606691) and @eviejmorris for [the fix](https://github.com/bodleian/wacksy/commit/d7cae2fcee0656eb01eecd26b20a447ecc01cabd).
- Replaced example code with a doctest, and added usage example to readme.
- Bumped the MSRV to 1.87.
- Moved the repository to the Bodleian organisation on GitHub.
- Use pretty assertions in tests.
- Wrote this changelog.

### Dependencies

- Updated [rawzip](https://lib.rs/crates/rawzip) to version 0.4.1, and refactored `as_zip_archive` to handle the new API.
- Added [short uuid](https://lib.rs/crates/short-uuid) for generating page ids.

## [0.1.0](https://github.com/bodleian/wacksy/compare/v0.0.2...v0.1.0) - 2025-09-26

Accidental early release of v0.1.0 without a changelog.
Changelog included in patch version.

## [0.0.2](https://github.com/bodleian/wacksy/compare/v0.0.1...v0.0.2) - 2025-08-06

This release involves some refactoring, different parts of the indexer are now in their own modules.
As a result of this, it was easier to write unit tests for each resource, so I've now done that, along with two integration tests.
The tests just cover the basics, I expect to expand these in future to check errors and other things.

The page record indexer now only indexes records according to a set of conditions which _guarantee_ the record is a web document.
Unfortunately the WACZ spec does not define what a page is in terms we can use here, so I have come up with the following conditions:

- The WARC record type is either Response, Revisit, or Resource
- The HTTP content-type is either `text/html`, `application/xhtml+xml`, or `text/plain`.
- The HTTP status code is 200 OK.

This is an imperfect best-guess attempt to pick out things which _might_ be pages from a WARC file.
The reason I filter for successful status codes is I realised that some failed requests return HTML pages in the response along with a 404 error.
Those are definitely _pages_, but I guess they're not what people want out of the `pages.jsonl` index.

I made a brief attempt to replace sha256 with the faster [blake3](https://github.com/BLAKE3-team/BLAKE3) hashing algorithm, but this breaks compatibility with `py-wacz`.
I think this is something which will have to wait until blake3 can be integrated into the python standard library [as part of hashlib](https://github.com/python/cpython/issues/83479).

### Dependencies

- This library now depends on [surt-rs](https://github.com/mijho/surt-rs) to create searchable url strings. It's a fairly minimal library and is more comprehensive than my own attempt to write a surt-ing function.
- Bump [rawzip](https://github.com/nickbabcock/rawzip) to 0.3 ([#41](https://github.com/bodleian/wacksy/pull/41)), thanks @nickbabcock!

## [0.0.1](https://github.com/bodleian/wacksy/compare/v0.0.1-beta...v0.0.1) - 2025-06-20

As of this point, the WACZ and indexer can output (almost) everything needed from a WARC file to a fully spec-compliant WACZ file.
The last thing missing was the pages.jsonl file, which is now produced when reading through the WARC file as part of the indexer.
I want to avoid reading through the WARC twice to produce two files, so have wrapped everything into one indexer, again there's probably a better way of doing this.

The other happy change in this release is removing code duplication from the WARC reader in case of gzipped and non-gzipped files.
First time I've tried using type generics in Rust, the code is messy, but it works.

### Added

- *(indexer)* Use type generics to eliminate code duplication when iterating through records, this finally gets rid of an awkward situation where I was having to maintain two separate iterators.
- Add pages indexer to wacz writer, with a struct for page records, this is the main thing in this release.

### Fixed

- add newline to page records, needed for pages.jsonl format, closes #37, nice and easy change
- *(indexer)* skip serialising null fields in page record
- *(datapackage)* pass cdxj_index_bytes through to the datapackage

### Other

Lots more little documentation/readme changes and additions. Code refactoring, etc.

- *(indexer)* use core instead of standard libraries for error formatting
- Add serde features to dependencies, update cargofile.
- *(datapackage)* move compose_datapackage into datapackage implementation
- *(datapackage)* `DataPackageResource::new` now returns a result/error rather than panicking
- *(indexer)* use httparse to parse http status code from response and remove the happily redundant cut_http_headers_from_record function

## [0.0.1-beta](https://github.com/bodleian/wacksy/compare/v0.0.1-alpha...v0.0.1-beta) - 2025-05-16

Work on this version was mostly refactoring, adding structured types and error handling, and some documentation (only just started).

Still on my to-do list is to use the indexer to also create pages.jsonl files.

### Fixed

- Replace wrapping_add in loop counter with enumerate, closes #29.
- *(indexer)* return the same error message for gzipped and non-gzipped files. I have tried to simplify the code for processing both gzipped and non-gzipped files. There's still unnecessary duplication but it's the best I can do for the moment.

### Other

- Document some DataPackage structs, better documentation coming once this is properly finished!
- As a style change, this now uses explicit returns everywhere, and I have set lints in cargo.toml to enforce this
- *(indexer)* many of the index functions are now implemented on types. The completed index is returned *as a struct*, which has a display implementation to write it out to json.
- *(datapackage)* propagate errors upwards, there are still some panics, but structured error handling is a lot more comprehensive now. Happy and unhappy paths are a little clearer to identify.
- Update README with link to a funny meme 🙂

## [0.0.1-alpha](https://github.com/bodleian/wacksy/releases/tag/v0.0.1-alpha) - 2025-04-05

At this stage the library can read a WARC file to produce a CDXJ index, and a datapackage.

### Added

- *(indexer)* types for `DataPackage` and `DataPackageResource`
- *(indexer)* various types for `CXDJIndexRecord`
