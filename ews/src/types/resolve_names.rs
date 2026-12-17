/* This Source Code Form is subject to the terms of the Mozilla Public
 * License, v. 2.0. If a copy of the MPL was not distributed with this
 * file, You can obtain one at http://mozilla.org/MPL/2.0/. */

//! `ResolveNames`: the mailboxes and contacts an ambiguous name, such as part
//! of a person's name or address, may stand for.
//!
//! Exchange answers a name that matches several entries with a `Warning`
//! (`ErrorNameResolutionMultipleResults`) that still carries all of them, and
//! a name that matches none with an `Error`
//! (`ErrorNameResolutionNoResults`).
//!
//! Only the commonly needed contact properties are modeled.

use ews_proc_macros::operation_response;
use serde::Deserialize;
use xml_struct::XmlSerialize;

use crate::{Mailbox, MESSAGES_NS_URI};

/// A request for the entries a name may stand for.
///
/// See <https://learn.microsoft.com/en-us/exchange/client-developer/web-service-reference/resolvenames>
#[derive(Clone, Debug, XmlSerialize)]
#[xml_struct(default_ns = MESSAGES_NS_URI)]
#[operation_response(ResolveNamesResponseMessage)]
pub struct ResolveNames {
    /// Whether to return the contact data of each entry beside its mailbox.
    #[xml_struct(attribute)]
    pub return_full_contact_data: bool,

    /// Where to look: the directory, the user's contacts, or both in either
    /// order. Exchange searches the directory and then the contacts if not set.
    #[xml_struct(attribute)]
    pub search_scope: Option<ResolveNamesSearchScope>,

    /// Which properties of a contact to return. Requires Exchange 2010 SP2 or
    /// later.
    #[xml_struct(attribute)]
    pub contact_data_shape: Option<ContactDataShape>,

    /// The name to resolve.
    pub unresolved_entry: String,
}

/// Where [`ResolveNames`] looks for entries.
///
/// See <https://learn.microsoft.com/en-us/exchange/client-developer/web-service-reference/resolvenames#attributes>
#[derive(Clone, Copy, Debug, XmlSerialize)]
#[xml_struct(text)]
pub enum ResolveNamesSearchScope {
    ActiveDirectory,
    ActiveDirectoryContacts,
    Contacts,
    ContactsActiveDirectory,
}

/// The properties of a contact a [`ResolveNames`] response carries.
///
/// See <https://learn.microsoft.com/en-us/exchange/client-developer/web-service-reference/resolvenames#attributes>
#[derive(Clone, Copy, Debug, XmlSerialize)]
#[xml_struct(text)]
pub enum ContactDataShape {
    IdOnly,
    Default,
    AllProperties,
}

/// See <https://learn.microsoft.com/en-us/exchange/client-developer/web-service-reference/resolvenamesresponsemessage>
#[derive(Clone, Debug, Deserialize, PartialEq, Eq)]
#[serde(rename_all = "PascalCase")]
pub struct ResolveNamesResponseMessage {
    pub resolution_set: ResolutionSet,
}

/// The entries a name may stand for.
///
/// See <https://learn.microsoft.com/en-us/exchange/client-developer/web-service-reference/resolutionset>
#[derive(Clone, Debug, Deserialize, PartialEq, Eq)]
#[serde(rename_all = "PascalCase")]
pub struct ResolutionSet {
    #[serde(rename = "@TotalItemsInView")]
    pub total_items_in_view: Option<usize>,

    /// Whether the entries returned are all there are; Exchange returns at
    /// most 100.
    #[serde(rename = "@IncludesLastItemInRange")]
    pub includes_last_item_in_range: Option<bool>,

    #[serde(rename = "Resolution", default)]
    pub resolutions: Vec<Resolution>,
}

/// One entry a name may stand for.
///
/// See <https://learn.microsoft.com/en-us/exchange/client-developer/web-service-reference/resolution>
#[derive(Clone, Debug, Deserialize, PartialEq, Eq)]
#[serde(rename_all = "PascalCase")]
pub struct Resolution {
    pub mailbox: Mailbox,

    /// Present if the request asked for full contact data.
    pub contact: Option<Contact>,
}

/// The contact data of a [`Resolution`], from the directory or the user's
/// contacts.
///
/// See <https://learn.microsoft.com/en-us/exchange/client-developer/web-service-reference/contact>
#[derive(Clone, Debug, Default, Deserialize, PartialEq, Eq)]
#[serde(rename_all = "PascalCase")]
pub struct Contact {
    pub display_name: Option<String>,

    pub given_name: Option<String>,

    pub surname: Option<String>,

    pub company_name: Option<String>,

    pub department: Option<String>,

    pub job_title: Option<String>,

    pub office_location: Option<String>,

    /// `ActiveDirectory` or `Store`, the user's contacts.
    pub contact_source: Option<String>,

    /// The mail alias of a directory entry. Requires Exchange 2010 SP2 or
    /// later.
    pub alias: Option<String>,
}

#[cfg(test)]
mod tests {
    use crate::{
        response::{ResponseCode, ResponseError},
        test_utils::{assert_deserialized_content, assert_serialized_content, minify_xml},
        MailboxType, ResponseClass, ResponseMessages,
    };

    use super::*;

    #[test]
    fn test_serialize_resolve_names() {
        let request = ResolveNames {
            return_full_contact_data: true,
            search_scope: Some(ResolveNamesSearchScope::ActiveDirectoryContacts),
            contact_data_shape: Some(ContactDataShape::Default),
            unresolved_entry: "bob".into(),
        };

        let expected = minify_xml(
            r#"
            <ResolveNames xmlns="http://schemas.microsoft.com/exchange/services/2006/messages" ReturnFullContactData="true" SearchScope="ActiveDirectoryContacts" ContactDataShape="Default">
              <UnresolvedEntry>bob</UnresolvedEntry>
            </ResolveNames>"#,
        );

        assert_serialized_content(&request, "ResolveNames", &expected);
    }

    #[test]
    fn test_deserialize_resolve_names_response() {
        let content = r#"
            <m:ResolveNamesResponse
                xmlns:m="http://schemas.microsoft.com/exchange/services/2006/messages"
                xmlns:t="http://schemas.microsoft.com/exchange/services/2006/types">
              <m:ResponseMessages>
                <m:ResolveNamesResponseMessage ResponseClass="Warning">
                  <m:MessageText>Multiple results were found.</m:MessageText>
                  <m:ResponseCode>ErrorNameResolutionMultipleResults</m:ResponseCode>
                  <m:DescriptiveLinkKey>0</m:DescriptiveLinkKey>
                  <m:ResolutionSet TotalItemsInView="2" IncludesLastItemInRange="true">
                    <t:Resolution>
                      <t:Mailbox>
                        <t:Name>Bob Meier</t:Name>
                        <t:EmailAddress>bob.meier@test.com</t:EmailAddress>
                        <t:RoutingType>SMTP</t:RoutingType>
                        <t:MailboxType>Mailbox</t:MailboxType>
                      </t:Mailbox>
                      <t:Contact>
                        <t:DisplayName>Bob Meier</t:DisplayName>
                        <t:GivenName>Bob</t:GivenName>
                        <t:Initials>BM</t:Initials>
                        <t:CompanyName>Test GmbH</t:CompanyName>
                        <t:EmailAddresses>
                          <t:Entry Key="EmailAddress1">SMTP:bob.meier@test.com</t:Entry>
                        </t:EmailAddresses>
                        <t:PhoneNumbers>
                          <t:Entry Key="BusinessPhone">+49 30 1234</t:Entry>
                        </t:PhoneNumbers>
                        <t:ContactSource>ActiveDirectory</t:ContactSource>
                        <t:Alias>bmeier</t:Alias>
                        <t:Department>Cardiology</t:Department>
                        <t:JobTitle>Senior Physician</t:JobTitle>
                        <t:OfficeLocation>Building 2</t:OfficeLocation>
                        <t:Surname>Meier</t:Surname>
                      </t:Contact>
                    </t:Resolution>
                    <t:Resolution>
                      <t:Mailbox>
                        <t:Name>Bob Schulz</t:Name>
                        <t:EmailAddress>bob@example.org</t:EmailAddress>
                        <t:RoutingType>SMTP</t:RoutingType>
                        <t:MailboxType>Contact</t:MailboxType>
                      </t:Mailbox>
                    </t:Resolution>
                  </m:ResolutionSet>
                </m:ResolveNamesResponseMessage>
                <m:ResolveNamesResponseMessage ResponseClass="Error">
                  <m:MessageText>No results were found.</m:MessageText>
                  <m:ResponseCode>ErrorNameResolutionNoResults</m:ResponseCode>
                  <m:DescriptiveLinkKey>0</m:DescriptiveLinkKey>
                </m:ResolveNamesResponseMessage>
              </m:ResponseMessages>
            </m:ResolveNamesResponse>"#;

        let expected = ResolveNamesResponse {
            response_messages: ResponseMessages {
                response_messages: vec![
                    ResponseClass::Warning(ResolveNamesResponseMessage {
                        resolution_set: ResolutionSet {
                            total_items_in_view: Some(2),
                            includes_last_item_in_range: Some(true),
                            resolutions: vec![
                                Resolution {
                                    mailbox: Mailbox {
                                        name: Some("Bob Meier".into()),
                                        email_address: Some("bob.meier@test.com".into()),
                                        routing_type: Some("SMTP".into()),
                                        mailbox_type: Some(MailboxType::Mailbox),
                                        item_id: None,
                                    },
                                    contact: Some(Contact {
                                        display_name: Some("Bob Meier".into()),
                                        given_name: Some("Bob".into()),
                                        surname: Some("Meier".into()),
                                        company_name: Some("Test GmbH".into()),
                                        department: Some("Cardiology".into()),
                                        job_title: Some("Senior Physician".into()),
                                        office_location: Some("Building 2".into()),
                                        contact_source: Some("ActiveDirectory".into()),
                                        alias: Some("bmeier".into()),
                                    }),
                                },
                                Resolution {
                                    mailbox: Mailbox {
                                        name: Some("Bob Schulz".into()),
                                        email_address: Some("bob@example.org".into()),
                                        routing_type: Some("SMTP".into()),
                                        mailbox_type: Some(MailboxType::Contact),
                                        item_id: None,
                                    },
                                    contact: None,
                                },
                            ],
                        },
                    }),
                    ResponseClass::Error(ResponseError {
                        message_text: "No results were found.".into(),
                        response_code: ResponseCode::ErrorNameResolutionNoResults,
                        message_xml: None,
                    }),
                ],
            },
        };

        assert_deserialized_content(content, expected);
    }
}
