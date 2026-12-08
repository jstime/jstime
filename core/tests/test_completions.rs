use jstime_core as jstime;

mod common;

#[cfg(test)]
mod completions {
    use super::*;

    #[test]
    fn get_global_names_returns_builtin_apis() {
        let _setup_guard = common::setup();
        let options = jstime::Options::default();
        let mut jstime = jstime::JSTime::new(options);

        let globals = jstime.get_global_names();

        // Should include jstime built-in APIs
        assert!(globals.iter().any(|i| i == "console"));
        assert!(globals.iter().any(|i| i == "setTimeout"));
        assert!(globals.iter().any(|i| i == "setInterval"));
        assert!(globals.iter().any(|i| i == "clearTimeout"));
        assert!(globals.iter().any(|i| i == "clearInterval"));
        assert!(globals.iter().any(|i| i == "fetch"));
        assert!(globals.iter().any(|i| i == "URL"));
        assert!(globals.iter().any(|i| i == "URLSearchParams"));
        assert!(globals.iter().any(|i| i == "crypto"));
        assert!(globals.iter().any(|i| i == "performance"));
        assert!(globals.iter().any(|i| i == "process"));
        assert!(globals.iter().any(|i| i == "atob"));
        assert!(globals.iter().any(|i| i == "btoa"));
        assert!(globals.iter().any(|i| i == "TextEncoder"));
        assert!(globals.iter().any(|i| i == "TextDecoder"));
        assert!(globals.iter().any(|i| i == "Event"));
        assert!(globals.iter().any(|i| i == "EventTarget"));
        assert!(globals.iter().any(|i| i == "structuredClone"));
        assert!(globals.iter().any(|i| i == "queueMicrotask"));

        // Should include standard JS built-ins
        assert!(globals.iter().any(|i| i == "Math"));
        assert!(globals.iter().any(|i| i == "Array"));
        assert!(globals.iter().any(|i| i == "Object"));
        assert!(globals.iter().any(|i| i == "String"));
        assert!(globals.iter().any(|i| i == "Number"));
        assert!(globals.iter().any(|i| i == "Boolean"));
        assert!(globals.iter().any(|i| i == "Date"));
        assert!(globals.iter().any(|i| i == "JSON"));
        assert!(globals.iter().any(|i| i == "Promise"));
        assert!(globals.iter().any(|i| i == "RegExp"));
        assert!(globals.iter().any(|i| i == "Error"));
        assert!(globals.iter().any(|i| i == "WebAssembly"));
    }

    #[test]
    fn get_global_names_includes_user_defined() {
        let _setup_guard = common::setup();
        let options = jstime::Options::default();
        let mut jstime = jstime::JSTime::new(options);

        // Define a global variable
        jstime
            .run_script("globalThis.myCustomGlobal = 42;", "test")
            .unwrap();

        let globals = jstime.get_global_names();
        assert!(globals.iter().any(|i| i == "myCustomGlobal"));
    }

    #[test]
    fn get_property_names_for_console() {
        let _setup_guard = common::setup();
        let options = jstime::Options::default();
        let mut jstime = jstime::JSTime::new(options);

        let props = jstime.get_property_names("console");

        assert!(props.iter().any(|i| i == "log"));
        assert!(props.iter().any(|i| i == "error"));
        assert!(props.iter().any(|i| i == "warn"));
        assert!(props.iter().any(|i| i == "info"));
        assert!(props.iter().any(|i| i == "debug"));
    }

    #[test]
    fn get_property_names_for_math() {
        let _setup_guard = common::setup();
        let options = jstime::Options::default();
        let mut jstime = jstime::JSTime::new(options);

        let props = jstime.get_property_names("Math");

        // Static properties
        assert!(props.iter().any(|i| i == "PI"));
        assert!(props.iter().any(|i| i == "E"));
        // Methods
        assert!(props.iter().any(|i| i == "sin"));
        assert!(props.iter().any(|i| i == "cos"));
        assert!(props.iter().any(|i| i == "abs"));
        assert!(props.iter().any(|i| i == "max"));
        assert!(props.iter().any(|i| i == "min"));
        assert!(props.iter().any(|i| i == "random"));
    }

    #[test]
    fn get_property_names_for_process() {
        let _setup_guard = common::setup();
        let options = jstime::Options::default();
        let mut jstime = jstime::JSTime::new(options);

        let props = jstime.get_property_names("process");

        assert!(props.iter().any(|i| i == "env"));
        assert!(props.iter().any(|i| i == "argv"));
        assert!(props.iter().any(|i| i == "cwd"));
        assert!(props.iter().any(|i| i == "exit"));
        assert!(props.iter().any(|i| i == "stdout"));
        assert!(props.iter().any(|i| i == "stderr"));
        assert!(props.iter().any(|i| i == "stdin"));
    }

    #[test]
    fn get_property_names_for_crypto() {
        let _setup_guard = common::setup();
        let options = jstime::Options::default();
        let mut jstime = jstime::JSTime::new(options);

        let props = jstime.get_property_names("crypto");

        assert!(props.iter().any(|i| i == "getRandomValues"));
        assert!(props.iter().any(|i| i == "randomUUID"));
        assert!(props.iter().any(|i| i == "subtle"));
    }

    #[test]
    fn get_property_names_for_nonexistent_object() {
        let _setup_guard = common::setup();
        let options = jstime::Options::default();
        let mut jstime = jstime::JSTime::new(options);

        let props = jstime.get_property_names("nonExistentObject");
        assert!(props.is_empty());
    }

    #[test]
    fn get_property_names_for_null() {
        let _setup_guard = common::setup();
        let options = jstime::Options::default();
        let mut jstime = jstime::JSTime::new(options);

        let props = jstime.get_property_names("null");
        assert!(props.is_empty());
    }

    #[test]
    fn get_property_names_for_undefined() {
        let _setup_guard = common::setup();
        let options = jstime::Options::default();
        let mut jstime = jstime::JSTime::new(options);

        let props = jstime.get_property_names("undefined");
        assert!(props.is_empty());
    }

    #[test]
    fn get_property_names_for_user_defined_object() {
        let _setup_guard = common::setup();
        let options = jstime::Options::default();
        let mut jstime = jstime::JSTime::new(options);

        // Define a custom object
        jstime
            .run_script("globalThis.myObj = { foo: 1, bar: 2, baz: 3 };", "test")
            .unwrap();

        let props = jstime.get_property_names("myObj");
        assert!(props.iter().any(|i| i == "foo"));
        assert!(props.iter().any(|i| i == "bar"));
        assert!(props.iter().any(|i| i == "baz"));
    }

    #[test]
    fn get_property_names_for_lexical_binding_object() {
        let _setup_guard = common::setup();
        let options = jstime::Options::default();
        let mut jstime = jstime::JSTime::new(options);

        jstime
            .run_script("const lexicalObj = { foo: 1, bar: 2 };", "test")
            .unwrap();

        let props = jstime.get_property_names("lexicalObj");
        assert!(props.iter().any(|i| i == "foo"));
        assert!(props.iter().any(|i| i == "bar"));
    }

    #[test]
    fn get_property_names_handles_nested_properties() {
        let _setup_guard = common::setup();
        let options = jstime::Options::default();
        let mut jstime = jstime::JSTime::new(options);

        // crypto.subtle is a nested object
        let props = jstime.get_property_names("crypto.subtle");

        assert!(props.iter().any(|i| i == "digest"));
    }

    #[test]
    fn get_property_names_rejects_unsafe_expressions() {
        let _setup_guard = common::setup();
        let options = jstime::Options::default();
        let mut jstime = jstime::JSTime::new(options);

        // Expressions with special characters should be rejected
        assert!(jstime.get_property_names("console;alert(1)").is_empty());
        assert!(jstime.get_property_names("console()").is_empty());
        assert!(jstime.get_property_names("console[0]").is_empty());
        assert!(jstime.get_property_names("console + ''").is_empty());
        assert!(jstime.get_property_names("'test'").is_empty());
        assert!(jstime.get_property_names("1 + 1").is_empty());
        assert!(jstime.get_property_names("").is_empty());
    }

    #[test]
    fn get_property_names_allows_safe_expressions() {
        let _setup_guard = common::setup();
        let options = jstime::Options::default();
        let mut jstime = jstime::JSTime::new(options);

        // Safe expressions with alphanumeric, underscore, dollar sign, and dots should work
        assert!(!jstime.get_property_names("Math").is_empty());
        assert!(!jstime.get_property_names("console").is_empty());
        assert!(!jstime.get_property_names("crypto.subtle").is_empty());

        // Define an object with underscores
        jstime
            .run_script("globalThis.my_object = { test: 1 };", "test")
            .unwrap();
        assert!(!jstime.get_property_names("my_object").is_empty());

        jstime
            .run_script("const $myObject = { test: 1 };", "test")
            .unwrap();
        assert!(!jstime.get_property_names("$myObject").is_empty());
    }
}
