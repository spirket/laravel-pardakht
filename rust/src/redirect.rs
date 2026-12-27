use std::fmt::Write as _;

use laravel::http::{IntoResponse, Redirect, Response};
use laravel::view::Html;

use crate::Payment;

/// Sends the customer to the gateway. Some banks need a posted form, which the page sends by
/// itself.
pub fn redirect(payment: &Payment) -> Response {
    if payment.redirect_fields.is_empty() {
        return Redirect::to(&payment.redirect_url).into_response();
    }
    let mut fields = String::new();
    for (name, value) in &payment.redirect_fields {
        let _ = writeln!(
            fields,
            r#"<input type="hidden" name="{}" value="{}">"#,
            escape(name),
            escape(value)
        );
    }

    // The button is for browsers and policies that don't run the script.
    Html::raw(format!(
        r#"<!DOCTYPE html>
<html lang="fa" dir="rtl">
<head><meta charset="utf-8"><title>انتقال به درگاه پرداخت</title></head>
<body>
<form method="POST" action="{}">
{fields}<button>انتقال به درگاه پرداخت</button>
</form>
<script>document.forms[0].submit()</script>
</body>
</html>
"#,
        escape(&payment.redirect_url)
    ))
    .into_response()
}

fn escape(text: &str) -> String {
    text.replace('&', "&amp;")
        .replace('<', "&lt;")
        .replace('>', "&gt;")
        .replace('"', "&quot;")
}
