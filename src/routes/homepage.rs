use axum::response::Html;

const CONTENTS: Html<&'static str> = Html(include_str!("../../templates/index.html"));

/// Serves a basic, static, homepage showing that Strompriser is running on the port.
pub async fn index() -> Html<&'static str> {
    CONTENTS
}

#[cfg(test)]
mod tests {
    use super::*;
    use googletest::prelude::*;

    #[gtest]
    fn test_template_has_contents() {
        expect_that!(CONTENTS.0, char_count(ge(50)));
    }

    #[gtest]
    fn test_template_looks_html() {
        expect_that!(
            CONTENTS.0,
            starts_with("<!doctype html>")
                .ignoring_unicode_case()
                .ignoring_outer_whitespace()
        );
        expect_that!(
            CONTENTS.0,
            ends_with("</html>")
                .ignoring_unicode_case()
                .ignoring_outer_whitespace()
        );
    }
}
