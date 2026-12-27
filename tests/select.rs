use crate::test;
use chromiumoxide::error::CdpError;

#[tokio::test]
async fn select_by_value_and_bubble_events() {
    test(async |browser| {
        let page = browser.new_page("about:blank").await.unwrap();
        page.set_content(r#"
            <select id="fruit">
                <option selected>old</option>
                <option value="pear">Green</option>
                <option value="pear">Red</option>
            </select>
            <script>
              window.events = [];
              for (const type of ["input", "change"]) {
                document.addEventListener(type, e => events.push([e.type, e.target.value, e.target.selectedIndex]));
              }
            </script>
        "#).await.unwrap();

        assert_eq!(page.select("#fruit", "pear").await.unwrap(), ["pear"]);
        let select = page.find_element("#fruit").await.unwrap();
        assert!(select.select("missing").await.unwrap().is_empty());
        assert_eq!(
            page.evaluate("window.events").await.unwrap().value(),
            Some(&serde_json::json!([
                ["input", "pear", 1],
                ["change", "pear", 1],
                ["input", "", -1],
                ["change", "", -1]
            ]))
        );
    }).await;
}

#[tokio::test]
async fn select_multiple_in_document_order() {
    test(async |browser| {
        let page = browser.new_page("about:blank").await.unwrap();
        page.set_content(
            r#"
            <select multiple>
                <option selected>old</option>
                <optgroup label="group">
                    <option value="a">First</option>
                    <option value="a">Also first</option>
                </optgroup>
                <option>it's "雪" \</option>
            </select>
        "#,
        )
        .await
        .unwrap();
        let literal = r#"it's "雪" \"#;
        let values = page
            .select_options("select", [literal, "a", "a", "other"])
            .await
            .unwrap();
        assert_eq!(values, ["a", literal]);
        assert_eq!(
            page.evaluate(
                "Array.from(document.querySelector('select').selectedOptions, o => o.index)"
            )
            .await
            .unwrap()
            .value(),
            Some(&serde_json::json!([1, 2, 3]))
        );

        let select = page.find_element("select").await.unwrap();
        assert!(
            select
                .select_options(Vec::<String>::new())
                .await
                .unwrap()
                .is_empty()
        );
        assert_eq!(
            page.evaluate("document.querySelector('select').selectedIndex")
                .await
                .unwrap()
                .value(),
            Some(&serde_json::json!(-1))
        );
    })
    .await;
}

#[tokio::test]
async fn select_rejects_invalid_targets() {
    test(async |browser| {
        let page = browser.new_page("about:blank").await.unwrap();
        assert!(page.select("select", "missing").await.is_err());
        assert!(matches!(
            page.select("body", "invalid").await,
            Err(CdpError::JavascriptException(_))
        ));
    })
    .await;
}
