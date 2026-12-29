//! Tests of the module `message`.

use super::*;

#[test]
fn builder_keeps_the_order() {
    let message = UserMessage::new("config-test")
        .text("class", "Personne")
        .count("count", 2)
        .list("expected", &["a", "b"])
        .message("detail", UserMessage::new("config-inner"));
    let names: Vec<_> = message.args.iter().map(|(name, _)| *name).collect();
    assert_eq!(names, ["class", "count", "expected", "detail"]);
    assert_eq!(
        message.args[2].1,
        MessageArg::List(vec!["a".into(), "b".into()])
    );
}
