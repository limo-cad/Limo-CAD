// The same top-five results must reach both the bundled Help store and the desktop MCP client.
pub const QUERIES: [(&str, &str); 5] = [
    ("secondary units", "measure_precision"),
    ("local axes", "measure_delta"),
    ("missing hole", "history"),
    ("hidden body", "browser"),
    ("outside the bed", "print_prep"),
];
