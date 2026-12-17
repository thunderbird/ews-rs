/* This Source Code Form is subject to the terms of the Mozilla Public
 * License, v. 2.0. If a copy of the MPL was not distributed with this
 * file, You can obtain one at http://mozilla.org/MPL/2.0/. */

//! `ConvertId`: an item or folder id in another of Exchange's id formats.
//!
//! Only `AlternateId`, the form that names the mailbox an id belongs to, is
//! modeled; the public folder forms are not.

use ews_proc_macros::operation_response;
use serde::Deserialize;
use xml_struct::XmlSerialize;

use crate::MESSAGES_NS_URI;

/// A request to convert ids into another format.
///
/// See <https://learn.microsoft.com/en-us/exchange/client-developer/web-service-reference/convertid>
#[derive(Clone, Debug, XmlSerialize)]
#[xml_struct(default_ns = MESSAGES_NS_URI)]
#[operation_response(ConvertIdResponseMessage)]
pub struct ConvertId {
    /// The format to convert the ids into.
    #[xml_struct(attribute)]
    pub destination_format: IdFormat,

    /// The ids to convert.
    pub source_ids: Vec<SourceId>,
}

/// An id to convert.
#[derive(Clone, Debug, XmlSerialize)]
#[xml_struct(variant_ns_prefix = "t")]
pub enum SourceId {
    /// An id together with its format and the primary SMTP address of the
    /// mailbox it belongs to.
    ///
    /// See <https://learn.microsoft.com/en-us/exchange/client-developer/web-service-reference/alternateid>
    AlternateId {
        #[xml_struct(attribute)]
        format: IdFormat,

        #[xml_struct(attribute)]
        id: String,

        #[xml_struct(attribute)]
        mailbox: String,
    },
}

/// A converted id, as [`SourceId::AlternateId`] names it.
///
/// See <https://learn.microsoft.com/en-us/exchange/client-developer/web-service-reference/alternateid>
#[derive(Clone, Debug, Deserialize, PartialEq, Eq)]
pub struct AlternateId {
    #[serde(rename = "@Format")]
    pub format: IdFormat,

    #[serde(rename = "@Id")]
    pub id: String,

    #[serde(rename = "@Mailbox")]
    pub mailbox: String,
}

/// The formats Exchange ids come in.
///
/// See <https://learn.microsoft.com/en-us/exchange/client-developer/web-service-reference/idformattype>
#[derive(Clone, Copy, Debug, Deserialize, PartialEq, Eq, XmlSerialize)]
#[xml_struct(text)]
pub enum IdFormat {
    EwsLegacyId,
    EwsId,
    EntryId,
    HexEntryId,
    StoreId,
    OwaId,
}

/// See <https://learn.microsoft.com/en-us/exchange/client-developer/web-service-reference/convertidresponsemessage>
#[derive(Clone, Debug, Deserialize, PartialEq, Eq)]
#[serde(rename_all = "PascalCase")]
pub struct ConvertIdResponseMessage {
    pub alternate_id: AlternateId,
}

#[cfg(test)]
mod tests {
    use crate::{
        test_utils::{assert_deserialized_content, assert_serialized_content, minify_xml},
        ResponseClass, ResponseMessages,
    };

    use super::*;

    #[test]
    fn test_serialize_convert_id() {
        let request = ConvertId {
            destination_format: IdFormat::EwsId,
            source_ids: vec![SourceId::AlternateId {
                format: IdFormat::EwsId,
                id: "AAMkAGI2=".into(),
                mailbox: "nobody@example.invalid".into(),
            }],
        };

        let expected = minify_xml(
            r#"
            <ConvertId xmlns="http://schemas.microsoft.com/exchange/services/2006/messages" DestinationFormat="EwsId">
              <SourceIds>
                <t:AlternateId Format="EwsId" Id="AAMkAGI2=" Mailbox="nobody@example.invalid"/>
              </SourceIds>
            </ConvertId>"#,
        );

        assert_serialized_content(&request, "ConvertId", &expected);
    }

    #[test]
    fn test_deserialize_convert_id_response() {
        let content = r#"
            <m:ConvertIdResponse
                xmlns:m="http://schemas.microsoft.com/exchange/services/2006/messages"
                xmlns:t="http://schemas.microsoft.com/exchange/services/2006/types"
                xmlns:xsi="http://www.w3.org/2001/XMLSchema-instance">
              <m:ResponseMessages>
                <m:ConvertIdResponseMessage ResponseClass="Success">
                  <m:ResponseCode>NoError</m:ResponseCode>
                  <m:AlternateId xsi:type="t:AlternateIdType" Format="EwsId" Id="AAMkAGI2=" Mailbox="alice@example.org"/>
                </m:ConvertIdResponseMessage>
              </m:ResponseMessages>
            </m:ConvertIdResponse>"#;

        let expected = ConvertIdResponse {
            response_messages: ResponseMessages {
                response_messages: vec![ResponseClass::Success(ConvertIdResponseMessage {
                    alternate_id: AlternateId {
                        format: IdFormat::EwsId,
                        id: "AAMkAGI2=".into(),
                        mailbox: "alice@example.org".into(),
                    },
                })],
            },
        };

        assert_deserialized_content(content, expected);
    }
}
