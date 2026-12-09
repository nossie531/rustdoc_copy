#[cfg(all(feature = "from_md", feature = "doc_on"))]
mod doc_file;

#[cfg(all(feature = "from_rs", feature = "doc_on"))]
mod doc_share;

#[cfg(feature = "from_rs")]
mod doc_skip;
