use indexmap::IndexMap;
use ruff_python_trivia::leading_indentation;

mod google;
pub(super) mod preformatted;
pub(super) mod rst;

/// Returns docs for all parameters recognized in the given docstring.
pub(super) fn parameter_documentation(
    raw: &str,
    numpy_parameters: IndexMap<String, String>,
) -> IndexMap<String, String> {
    // Parse Google sections before PEP 257 normalization because normalization can erase the
    // indentation that distinguishes a nested section from a sibling. For example,
    // `Note:\n        context\n\n    Args:\n        value: docs` contains `Args` inside `Note`,
    // even though normalization aligns both headings.
    let mut parameters = google::parameter_documentation(raw);
    parameters.extend(numpy_parameters);
    parameters.extend(rst::parameter_documentation(raw));
    parameters
}

/// Calculates indentation width, advancing tabs to the next multiple of eight columns.
pub(super) fn indentation(line: &str) -> usize {
    leading_indentation(line)
        .bytes()
        .fold(0, |column, byte| match byte {
            b'\t' => (column / 8 + 1) * 8,
            _ => column + 1,
        })
}
