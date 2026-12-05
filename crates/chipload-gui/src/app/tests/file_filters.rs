// SPDX-License-Identifier: GPL-3.0-or-later
//! The file dialogs' filters (issue #18): the dialog on Linux matches an extension as
//! written, so each is offered in lower and upper case and `PART.DXF` is shown.

use crate::app::{
    DEPTH_MAP_FILES, DRAWING_FILES, IMPORT_FILES, LIBRARY_FILES, MODEL_FILES, PICTURE_FILES,
    PROJECT_FILES, STL_FILES,
};

#[test]
fn every_filter_offers_its_extensions_in_both_cases() {
    for list in [
        DRAWING_FILES,
        IMPORT_FILES,
        PICTURE_FILES,
        PROJECT_FILES,
        LIBRARY_FILES,
        STL_FILES,
        MODEL_FILES,
        DEPTH_MAP_FILES,
    ] {
        for ext in list {
            for wanted in [ext.to_lowercase(), ext.to_uppercase()] {
                assert!(
                    list.contains(&wanted.as_str()),
                    "{wanted} missing from {list:?}"
                );
            }
        }
    }
    assert!(DRAWING_FILES.contains(&"DXF"));
}
