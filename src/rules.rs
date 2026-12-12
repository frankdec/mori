use typst::{
    ecow::eco_format,
    foundations::{IntoValue, NativeElement, NativeRuleMap, ShowFn, Smart, Target::Html},
    model::RefElem,
};
use typst_html::{HtmlElem, attr, tag};

pub fn register(rules: &mut NativeRuleMap) {
    typst_html::register(rules);
    rules.replace::<RefElem>(Html, REF_RULE);
}

const REF_RULE: ShowFn<RefElem> = |elem, engine, styles| {
    let referee = elem.target.resolve();
    let sup = elem.supplement.get_cloned(styles);
    let content = match sup {
        Smart::Auto | Smart::Custom(None) => elem.target.into_value().display(),
        Smart::Custom(Some(supplement)) => supplement.resolve::<RefElem>(engine, styles, [])?,
    };
    Ok(HtmlElem::new(tag::data)
        .with_attr(attr::data, eco_format!("{referee}"))
        .with_attr(attr::class, eco_format!("mori-refelem"))
        .with_body(Some(content.spanned(elem.span())))
        .pack())
};
