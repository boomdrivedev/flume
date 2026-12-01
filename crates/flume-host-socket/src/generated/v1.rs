// Written by `weir schema gen` from version 1 of the store's schema. Do not edit it by hand.
#![allow(clippy::all, clippy::pedantic, clippy::nursery, missing_docs)]
///flume host's capacity: the host's agents running, its bound and its room, and each of its streams.
#[derive(
    ::livestore_schema::Event,
    ::serde::Deserialize,
    ::serde::Serialize,
    Clone,
    Debug
)]
#[event(name = "v1.Capacity")]
#[serde(deny_unknown_fields)]
pub struct Capacity {
    ///How many agents may run at once on the host, or null where the host has no bound.
    #[serde(deserialize_with = "::std::option::Option::deserialize")]
    pub bound: ::std::option::Option<i64>,
    ///How many more agents may start on the host: its bound less its agents running, 0 at the least, or null where the host has no bound.
    #[serde(deserialize_with = "::std::option::Option::deserialize")]
    pub room: ::std::option::Option<i64>,
    ///The host's agents running.
    pub running: i64,
    ///Each stream of the host.
    pub streams: ::std::vec::Vec<Stream>,
}
///One stream of the host: its name, its priority, its agents running, its bound and its room.
#[derive(::serde::Deserialize, ::serde::Serialize, Clone, Debug)]
#[serde(deny_unknown_fields)]
pub struct Stream {
    ///How many of the stream's agents may run at once, or null where the stream has no bound.
    #[serde(deserialize_with = "::std::option::Option::deserialize")]
    pub bound: ::std::option::Option<i64>,
    ///The stream's name, as the host's configuration declares it.
    pub name: ::std::string::String,
    ///The stream's priority.
    pub priority: i64,
    ///How many more of the stream's agents may start: its bound less its agents running, 0 at the least, or null where the stream has no bound.
    #[serde(deserialize_with = "::std::option::Option::deserialize")]
    pub room: ::std::option::Option<i64>,
    ///The stream's agents running.
    pub running: i64,
}
impl ::livestore_schema::SchemaType for Stream {
    fn schema() -> ::livestore_schema::ValueSchema {
        ::livestore_schema::value_schema::struct_([
            (
                "bound",
                <::std::option::Option<i64> as ::livestore_schema::SchemaType>::schema(),
            ),
            (
                "name",
                <::std::string::String as ::livestore_schema::SchemaType>::schema(),
            ),
            ("priority", <i64 as ::livestore_schema::SchemaType>::schema()),
            (
                "room",
                <::std::option::Option<i64> as ::livestore_schema::SchemaType>::schema(),
            ),
            ("running", <i64 as ::livestore_schema::SchemaType>::schema()),
        ])
    }
}
