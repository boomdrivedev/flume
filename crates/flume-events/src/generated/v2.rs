// Written by `weir schema gen` from version 2 of the store's schema. Do not edit it by hand.
#![allow(clippy::all, clippy::pedantic, clippy::nursery, missing_docs)]
///The launch and the number of the lease that a place runs under, or null for a place that no lease gave.
#[derive(::serde::Deserialize, ::serde::Serialize, Clone, Debug)]
#[serde(transparent)]
pub struct Lease(pub ::std::option::Option<LeaseInner>);
impl ::std::ops::Deref for Lease {
    type Target = ::std::option::Option<LeaseInner>;
    fn deref(&self) -> &::std::option::Option<LeaseInner> {
        &self.0
    }
}
impl ::std::convert::From<Lease> for ::std::option::Option<LeaseInner> {
    fn from(value: Lease) -> Self {
        value.0
    }
}
impl ::std::convert::From<::std::option::Option<LeaseInner>> for Lease {
    fn from(value: ::std::option::Option<LeaseInner>) -> Self {
        Self(value)
    }
}
///The launch and the number of the lease that a place runs under, or null for a place that no lease gave.
#[derive(::serde::Deserialize, ::serde::Serialize, Clone, Debug)]
#[serde(deny_unknown_fields)]
pub struct LeaseInner {
    ///The lease's launch, by the id planning gives it.
    pub launch: ::std::string::String,
    pub number: i64,
}
///How a run ended, in status's word for it: it delivered, it ended short, it finished, its agent was lost, its prompt was never begun, or its command failed.
#[derive(::serde::Deserialize, ::serde::Serialize, Clone, Debug)]
pub enum Outcome {
    #[serde(rename = "delivered")]
    Delivered,
    #[serde(rename = "ended-short")]
    EndedShort,
    #[serde(rename = "finished")]
    Finished,
    #[serde(rename = "lost")]
    Lost,
    #[serde(rename = "never-begun")]
    NeverBegun,
    #[serde(rename = "failed")]
    Failed,
}
///A run's id: a UUID version 7, hyphenated and in lower case, which the start makes before flume opens the run's agent or runs its command.
#[derive(::serde::Deserialize, ::serde::Serialize, Clone, Debug)]
#[serde(transparent)]
pub struct RunId(pub ::std::string::String);
impl ::std::ops::Deref for RunId {
    type Target = ::std::string::String;
    fn deref(&self) -> &::std::string::String {
        &self.0
    }
}
impl ::std::convert::From<RunId> for ::std::string::String {
    fn from(value: RunId) -> Self {
        value.0
    }
}
impl ::std::convert::From<::std::string::String> for RunId {
    fn from(value: ::std::string::String) -> Self {
        Self(value)
    }
}
///A run of a place's stage ended: the run by its id, the end's number within the run, its outcome, and when flume read it. A run ends more than once where its agent stops short and is answered. A command stage's run that failed ends `failed`. The write that records the end commits it first.
#[derive(
    ::livestore_schema::Event,
    ::serde::Deserialize,
    ::serde::Serialize,
    Clone,
    Debug
)]
#[event(name = "v2.StageEnded")]
#[serde(deny_unknown_fields)]
pub struct StageEnded {
    ///The end's number within its run, from 1.
    pub end: i64,
    ///When flume read the end.
    pub ended_at: Time,
    pub lease: Lease,
    pub outcome: Outcome,
    pub run_id: RunId,
}
///A moment, in RFC 3339 in UTC.
#[derive(::serde::Deserialize, ::serde::Serialize, Clone, Debug)]
#[serde(transparent)]
pub struct Time(pub ::std::string::String);
impl ::std::ops::Deref for Time {
    type Target = ::std::string::String;
    fn deref(&self) -> &::std::string::String {
        &self.0
    }
}
impl ::std::convert::From<Time> for ::std::string::String {
    fn from(value: Time) -> Self {
        value.0
    }
}
impl ::std::convert::From<::std::string::String> for Time {
    fn from(value: ::std::string::String) -> Self {
        Self(value)
    }
}
impl ::livestore_schema::SchemaType for Lease {
    fn schema() -> ::livestore_schema::ValueSchema {
        <::std::option::Option<LeaseInner> as ::livestore_schema::SchemaType>::schema()
    }
}
impl ::livestore_schema::SchemaType for LeaseInner {
    fn schema() -> ::livestore_schema::ValueSchema {
        ::livestore_schema::value_schema::struct_([
            (
                "launch",
                <::std::string::String as ::livestore_schema::SchemaType>::schema(),
            ),
            ("number", <i64 as ::livestore_schema::SchemaType>::schema()),
        ])
    }
}
impl ::livestore_schema::SchemaType for Outcome {
    fn schema() -> ::livestore_schema::ValueSchema {
        ::livestore_schema::value_schema::literals([
            "delivered",
            "ended-short",
            "finished",
            "lost",
            "never-begun",
            "failed",
        ])
    }
}
impl ::livestore_schema::SchemaType for RunId {
    fn schema() -> ::livestore_schema::ValueSchema {
        <::std::string::String as ::livestore_schema::SchemaType>::schema()
    }
}
impl ::livestore_schema::SchemaType for Time {
    fn schema() -> ::livestore_schema::ValueSchema {
        <::std::string::String as ::livestore_schema::SchemaType>::schema()
    }
}
