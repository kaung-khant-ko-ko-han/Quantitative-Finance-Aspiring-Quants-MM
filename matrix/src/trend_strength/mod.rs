// trend_strength matrix — configurable scoring rules as JSON/YAML


pub fn default_config() -> &'static str {
    r#"{
        "name": "trend_strength",
        "rules": [],
        "thresholds": [
            {"min": 0.0, "max": 20.0, "label": "Weak"},
            {"min": 20.0, "max": 50.0, "label": "Moderate"},
            {"min": 50.0, "max": 80.0, "label": "Strong"},
            {"min": 80.0, "max": 100.0, "label": "Very Strong"}
        ]
    }"#
}
