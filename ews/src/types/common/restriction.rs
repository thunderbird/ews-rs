/* This Source Code Form is subject to the terms of the Mozilla Public
 * License, v. 2.0. If a copy of the MPL was not distributed with this
 * file, You can obtain one at http://mozilla.org/MPL/2.0/. */

use quick_xml::Writer;
use xml_struct::XmlSerialize;

use crate::PathToElement;

/// A filter limiting the items or folders a `FindItem` or `FindFolder`
/// operation returns to those matching a search expression.
///
/// See <https://learn.microsoft.com/en-us/exchange/client-developer/web-service-reference/restriction>
#[derive(Clone, Debug, XmlSerialize)]
pub struct Restriction {
    #[xml_struct(flatten)]
    pub expression: SearchExpression,
}

/// A condition on the properties of an item or folder.
///
/// See <https://learn.microsoft.com/en-us/exchange/client-developer/web-service-reference/searchexpression>
#[derive(Clone, Debug, XmlSerialize)]
#[xml_struct(variant_ns_prefix = "t")]
#[allow(non_snake_case)]
pub enum SearchExpression {
    /// Matches when every one of the contained expressions matches.
    ///
    /// See <https://learn.microsoft.com/en-us/exchange/client-developer/web-service-reference/and>
    And(Vec<SearchExpression>),

    /// Matches when at least one of the contained expressions matches.
    ///
    /// See <https://learn.microsoft.com/en-us/exchange/client-developer/web-service-reference/or>
    Or(Vec<SearchExpression>),

    /// Matches when the contained expression does not.
    ///
    /// See <https://learn.microsoft.com/en-us/exchange/client-developer/web-service-reference/not>
    Not(Box<SearchExpression>),

    /// Matches when the property has a value.
    ///
    /// See <https://learn.microsoft.com/en-us/exchange/client-developer/web-service-reference/exists>
    Exists {
        #[xml_struct(flatten)]
        field_URI: PathToElement,
    },

    /// Matches when the property contains the constant, as configured by the
    /// containment mode and comparison.
    ///
    /// See <https://learn.microsoft.com/en-us/exchange/client-developer/web-service-reference/contains>
    Contains {
        #[xml_struct(attribute)]
        containment_mode: Option<ContainmentMode>,

        #[xml_struct(attribute)]
        containment_comparison: Option<ContainmentComparison>,

        #[xml_struct(flatten)]
        field_URI: PathToElement,

        #[xml_struct(ns_prefix = "t")]
        constant: Constant,
    },

    /// See <https://learn.microsoft.com/en-us/exchange/client-developer/web-service-reference/isequalto>
    IsEqualTo {
        #[xml_struct(flatten)]
        field_URI: PathToElement,

        #[xml_struct(ns_prefix = "t")]
        field_URI_or_constant: FieldURIOrConstant,
    },

    /// See <https://learn.microsoft.com/en-us/exchange/client-developer/web-service-reference/isnotequalto>
    IsNotEqualTo {
        #[xml_struct(flatten)]
        field_URI: PathToElement,

        #[xml_struct(ns_prefix = "t")]
        field_URI_or_constant: FieldURIOrConstant,
    },

    /// See <https://learn.microsoft.com/en-us/exchange/client-developer/web-service-reference/isgreaterthan>
    IsGreaterThan {
        #[xml_struct(flatten)]
        field_URI: PathToElement,

        #[xml_struct(ns_prefix = "t")]
        field_URI_or_constant: FieldURIOrConstant,
    },

    /// See <https://learn.microsoft.com/en-us/exchange/client-developer/web-service-reference/isgreaterthanorequalto>
    IsGreaterThanOrEqualTo {
        #[xml_struct(flatten)]
        field_URI: PathToElement,

        #[xml_struct(ns_prefix = "t")]
        field_URI_or_constant: FieldURIOrConstant,
    },

    /// See <https://learn.microsoft.com/en-us/exchange/client-developer/web-service-reference/islessthan>
    IsLessThan {
        #[xml_struct(flatten)]
        field_URI: PathToElement,

        #[xml_struct(ns_prefix = "t")]
        field_URI_or_constant: FieldURIOrConstant,
    },

    /// See <https://learn.microsoft.com/en-us/exchange/client-developer/web-service-reference/islessthanorequalto>
    IsLessThanOrEqualTo {
        #[xml_struct(flatten)]
        field_URI: PathToElement,

        #[xml_struct(ns_prefix = "t")]
        field_URI_or_constant: FieldURIOrConstant,
    },
}

/// A literal value in a search expression.
///
/// Every value is written as text, whatever the property's type: a date as
/// `2026-10-01T00:00:00Z`, a boolean as `true` or `false`.
///
/// See <https://learn.microsoft.com/en-us/exchange/client-developer/web-service-reference/constant>
#[derive(Clone, Debug, XmlSerialize)]
pub struct Constant {
    #[xml_struct(attribute)]
    pub value: String,
}

impl Constant {
    pub fn new(value: impl Into<String>) -> Self {
        Constant {
            value: value.into(),
        }
    }
}

/// What a property is compared against: a literal value or another property
/// of the same item.
///
/// See <https://learn.microsoft.com/en-us/exchange/client-developer/web-service-reference/fielduriorconstant>
#[derive(Clone, Debug)]
pub enum FieldURIOrConstant {
    Constant(Constant),
    Path(PathToElement),
}

// Written by hand because a path names its own element after its variant
// (`t:FieldURI`, `t:ExtendedFieldURI`, ...), while a constant needs one named
// for it.
impl XmlSerialize for FieldURIOrConstant {
    fn serialize_child_nodes<W>(&self, writer: &mut Writer<W>) -> Result<(), xml_struct::Error>
    where
        W: std::io::Write,
    {
        match self {
            FieldURIOrConstant::Constant(constant) => {
                constant.serialize_as_element(writer, "t:Constant")
            }
            FieldURIOrConstant::Path(path) => path.serialize_child_nodes(writer),
        }
    }
}

/// Which part of a property's value must match the constant in a `Contains`
/// expression.
///
/// See <https://learn.microsoft.com/en-us/exchange/client-developer/web-service-reference/contains#containmentmode-attribute>
#[derive(Clone, Copy, Debug, XmlSerialize)]
#[xml_struct(text)]
pub enum ContainmentMode {
    FullString,
    Prefixed,
    Substring,
    PrefixOnWords,
    ExactPhrase,
}

/// How strictly the constant in a `Contains` expression is compared.
///
/// See <https://learn.microsoft.com/en-us/exchange/client-developer/web-service-reference/contains#containmentcomparison-attribute>
#[derive(Clone, Copy, Debug, XmlSerialize)]
#[xml_struct(text)]
pub enum ContainmentComparison {
    Exact,
    IgnoreCase,
    IgnoreNonSpacingCharacters,
    Loose,
    IgnoreCaseAndNonSpacingCharacters,
    LooseAndIgnoreCase,
    LooseAndIgnoreNonSpace,
    LooseAndIgnoreCaseAndIgnoreNonSpace,
}

/// One key of a sort order: a property and the direction to sort it in.
///
/// An enum of one variant because `xml_struct` names an element only after a
/// variant, and a sort order is a sequence of `t:FieldOrder` elements.
///
/// See <https://learn.microsoft.com/en-us/exchange/client-developer/web-service-reference/fieldorder>
#[derive(Clone, Debug, XmlSerialize)]
#[xml_struct(variant_ns_prefix = "t")]
#[allow(non_snake_case)]
pub enum SortKey {
    FieldOrder {
        #[xml_struct(attribute)]
        order: SortDirection,

        #[xml_struct(flatten)]
        field_URI: PathToElement,
    },
}

impl SortKey {
    pub fn new(field: PathToElement, order: SortDirection) -> Self {
        SortKey::FieldOrder {
            order,
            field_URI: field,
        }
    }
}

/// See <https://learn.microsoft.com/en-us/exchange/client-developer/web-service-reference/fieldorder#order-attribute>
#[derive(Clone, Copy, Debug, XmlSerialize)]
#[xml_struct(text)]
pub enum SortDirection {
    Ascending,
    Descending,
}

#[cfg(test)]
mod tests {
    use crate::test_utils::{assert_serialized_content, minify_xml};

    use super::*;

    fn field(uri: &str) -> PathToElement {
        PathToElement::FieldURI {
            field_URI: uri.to_string(),
        }
    }

    #[test]
    fn test_serialize_contains() {
        let restriction = Restriction {
            expression: SearchExpression::Contains {
                containment_mode: Some(ContainmentMode::Substring),
                containment_comparison: Some(ContainmentComparison::IgnoreCase),
                field_URI: field("item:Subject"),
                constant: Constant::new("Weekly Report"),
            },
        };

        let expected = minify_xml(
            r#"
            <Restriction>
              <t:Contains ContainmentMode="Substring" ContainmentComparison="IgnoreCase">
                <t:FieldURI FieldURI="item:Subject"/>
                <t:Constant Value="Weekly Report"/>
              </t:Contains>
            </Restriction>"#,
        );

        assert_serialized_content(&restriction, "Restriction", &expected);
    }

    #[test]
    fn test_serialize_nested_expressions() {
        let restriction = Restriction {
            expression: SearchExpression::And(vec![
                SearchExpression::IsGreaterThanOrEqualTo {
                    field_URI: field("item:DateTimeReceived"),
                    field_URI_or_constant: FieldURIOrConstant::Constant(Constant::new(
                        "2026-10-01T00:00:00Z",
                    )),
                },
                SearchExpression::Not(Box::new(SearchExpression::IsEqualTo {
                    field_URI: field("message:IsRead"),
                    field_URI_or_constant: FieldURIOrConstant::Constant(Constant::new("true")),
                })),
                SearchExpression::IsLessThan {
                    field_URI: field("item:DateTimeReceived"),
                    field_URI_or_constant: FieldURIOrConstant::Path(field("item:DateTimeSent")),
                },
            ]),
        };

        let expected = minify_xml(
            r#"
            <Restriction>
              <t:And>
                <t:IsGreaterThanOrEqualTo>
                  <t:FieldURI FieldURI="item:DateTimeReceived"/>
                  <t:FieldURIOrConstant>
                    <t:Constant Value="2026-10-01T00:00:00Z"/>
                  </t:FieldURIOrConstant>
                </t:IsGreaterThanOrEqualTo>
                <t:Not>
                  <t:IsEqualTo>
                    <t:FieldURI FieldURI="message:IsRead"/>
                    <t:FieldURIOrConstant>
                      <t:Constant Value="true"/>
                    </t:FieldURIOrConstant>
                  </t:IsEqualTo>
                </t:Not>
                <t:IsLessThan>
                  <t:FieldURI FieldURI="item:DateTimeReceived"/>
                  <t:FieldURIOrConstant>
                    <t:FieldURI FieldURI="item:DateTimeSent"/>
                  </t:FieldURIOrConstant>
                </t:IsLessThan>
              </t:And>
            </Restriction>"#,
        );

        assert_serialized_content(&restriction, "Restriction", &expected);
    }

    #[test]
    fn test_serialize_constant_is_escaped() {
        let restriction = Restriction {
            expression: SearchExpression::Contains {
                containment_mode: None,
                containment_comparison: None,
                field_URI: field("item:Subject"),
                constant: Constant::new(r#"a "b" & <c>"#),
            },
        };

        let expected = minify_xml(
            r#"
            <Restriction>
              <t:Contains>
                <t:FieldURI FieldURI="item:Subject"/>
                <t:Constant Value="a &quot;b&quot; &amp; &lt;c&gt;"/>
              </t:Contains>
            </Restriction>"#,
        );

        assert_serialized_content(&restriction, "Restriction", &expected);
    }

    #[test]
    fn test_serialize_sort_order() {
        let sort_order = vec![
            SortKey::new(field("item:DateTimeReceived"), SortDirection::Descending),
            SortKey::new(field("item:Subject"), SortDirection::Ascending),
        ];

        let expected = minify_xml(
            r#"
            <SortOrder>
              <t:FieldOrder Order="Descending">
                <t:FieldURI FieldURI="item:DateTimeReceived"/>
              </t:FieldOrder>
              <t:FieldOrder Order="Ascending">
                <t:FieldURI FieldURI="item:Subject"/>
              </t:FieldOrder>
            </SortOrder>"#,
        );

        assert_serialized_content(&sort_order, "SortOrder", &expected);
    }
}
