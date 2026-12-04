//! Serde serializer for turning Rust values into Typst.
//! This is intentionally one-way as to avoid parsing Typst code, which can
//! cause desynchronization. Primarily, this makes it easier for the backend to
//! provide values to the Typst render when preparing client-side pages.

#[derive(Debug, Clone)]
struct Serializer<W: std::io::Write> {
    writer: W,
}

use std::{format, string::FromUtf8Error, write};

use serde::{ser, Serialize};

#[derive(Debug)]
pub enum Error {
    Serde(String),
    Io(std::io::Error),
    Utf8(FromUtf8Error),
}

impl std::fmt::Display for Error {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        match self {
            Self::Serde(err) => f.write_str(err.as_str()),
            Self::Io(err) => err.fmt(f),
            Self::Utf8(err) => err.fmt(f),
        }
    }
}

impl std::error::Error for Error {}

impl ser::Error for Error {
    fn custom<T: std::fmt::Display>(msg: T) -> Self {
        Self::Serde(format!("{}", msg))
    }
}

pub type Result<T> = std::result::Result<T, Error>;

pub fn to_writer<W, T>(writer: W, value: &T) -> Result<()>
where
    W: std::io::Write,
    T: ?Sized + Serialize,
{
    let mut ser = Serializer { writer };
    value.serialize(&mut ser)
}

pub fn to_string<T>(value: &T) -> Result<String>
where
    T: ?Sized + Serialize,
{
    let mut writer = Vec::with_capacity(128);
    to_writer(&mut writer, value)?;
    String::from_utf8(writer).map_err(Error::Utf8)
}

impl<W: std::io::Write> serde::ser::Serializer for &mut Serializer<W> {
    type Ok = ();
    type Error = Error;

    type SerializeSeq = Self;
    type SerializeTuple = Self;
    type SerializeTupleStruct = Self;
    type SerializeTupleVariant = Self;
    type SerializeMap = Self;
    type SerializeStruct = Self;
    type SerializeStructVariant = Self;

    fn serialize_bool(self, v: bool) -> std::prelude::v1::Result<Self::Ok, Self::Error> {
        write!(self.writer, "{}", v).map_err(Error::Io)
    }

    fn serialize_i8(self, v: i8) -> std::prelude::v1::Result<Self::Ok, Self::Error> {
        write!(self.writer, "{}", v).map_err(Error::Io)
    }

    fn serialize_i16(self, v: i16) -> std::prelude::v1::Result<Self::Ok, Self::Error> {
        write!(self.writer, "{}", v).map_err(Error::Io)
    }

    fn serialize_i32(self, v: i32) -> std::prelude::v1::Result<Self::Ok, Self::Error> {
        write!(self.writer, "{}", v).map_err(Error::Io)
    }

    fn serialize_i64(self, v: i64) -> std::prelude::v1::Result<Self::Ok, Self::Error> {
        write!(self.writer, "{}", v).map_err(Error::Io)
    }

    fn serialize_i128(self, v: i128) -> std::prelude::v1::Result<Self::Ok, Self::Error> {
        write!(self.writer, "{}", v).map_err(Error::Io)
    }

    fn serialize_u8(self, v: u8) -> std::prelude::v1::Result<Self::Ok, Self::Error> {
        write!(self.writer, "{}", v).map_err(Error::Io)
    }

    fn serialize_u16(self, v: u16) -> std::prelude::v1::Result<Self::Ok, Self::Error> {
        write!(self.writer, "{}", v).map_err(Error::Io)
    }

    fn serialize_u32(self, v: u32) -> std::prelude::v1::Result<Self::Ok, Self::Error> {
        write!(self.writer, "{}", v).map_err(Error::Io)
    }

    fn serialize_u64(self, v: u64) -> std::prelude::v1::Result<Self::Ok, Self::Error> {
        write!(self.writer, "{}", v).map_err(Error::Io)
    }

    fn serialize_u128(self, v: u128) -> std::prelude::v1::Result<Self::Ok, Self::Error> {
        write!(self.writer, "{}", v).map_err(Error::Io)
    }

    fn serialize_f32(self, v: f32) -> std::prelude::v1::Result<Self::Ok, Self::Error> {
        write!(self.writer, "{}", v).map_err(Error::Io)
    }

    fn serialize_f64(self, v: f64) -> std::prelude::v1::Result<Self::Ok, Self::Error> {
        write!(self.writer, "{}", v).map_err(Error::Io)
    }

    fn serialize_char(self, v: char) -> std::prelude::v1::Result<Self::Ok, Self::Error> {
        self.serialize_str(&v.to_string())
    }

    /// Creating the string via bytes prevents having to escape it, which could
    /// lead to Typst injection (an absolutely hilarious vulnerability).
    fn serialize_str(self, v: &str) -> std::prelude::v1::Result<Self::Ok, Self::Error> {
        write!(self.writer, "str(").map_err(Error::Io)?;
        self.serialize_bytes(v.as_bytes())?;
        write!(self.writer, ")").map_err(Error::Io)
    }

    fn serialize_bytes(self, v: &[u8]) -> std::prelude::v1::Result<Self::Ok, Self::Error> {
        use serde::ser::SerializeSeq;

        write!(self.writer, "bytes(").map_err(Error::Io)?;
        let mut seq = self.serialize_seq(Some(v.len()))?;
        for byte in v {
            seq.serialize_element(byte)?;
        }
        seq.end()?;
        write!(self.writer, ")").map_err(Error::Io)
    }

    fn serialize_none(self) -> std::prelude::v1::Result<Self::Ok, Self::Error> {
        write!(self.writer, "none").map_err(Error::Io)
    }

    fn serialize_some<T>(self, value: &T) -> std::prelude::v1::Result<Self::Ok, Self::Error>
    where
        T: ?Sized + Serialize,
    {
        value.serialize(self)
    }

    fn serialize_unit(self) -> std::prelude::v1::Result<Self::Ok, Self::Error> {
        write!(self.writer, "()").map_err(Error::Io)
    }

    fn serialize_unit_struct(
        self,
        _name: &'static str,
    ) -> std::prelude::v1::Result<Self::Ok, Self::Error> {
        write!(self.writer, "()").map_err(Error::Io)
    }

    fn serialize_unit_variant(
        self,
        _name: &'static str,
        _variant_index: u32,
        variant: &'static str,
    ) -> std::prelude::v1::Result<Self::Ok, Self::Error> {
        self.serialize_str(variant)
    }

    fn serialize_newtype_struct<T>(
        self,
        _name: &'static str,
        value: &T,
    ) -> std::prelude::v1::Result<Self::Ok, Self::Error>
    where
        T: ?Sized + Serialize,
    {
        value.serialize(self)
    }

    fn serialize_newtype_variant<T>(
        self,
        _name: &'static str,
        _variant_index: u32,
        variant: &'static str,
        value: &T,
    ) -> std::prelude::v1::Result<Self::Ok, Self::Error>
    where
        T: ?Sized + Serialize,
    {
        write!(self.writer, "(").map_err(Error::Io)?;
        variant.serialize(&mut *self)?;
        write!(self.writer, ":").map_err(Error::Io)?;
        value.serialize(&mut *self)?;
        write!(self.writer, ")").map_err(Error::Io)
    }

    fn serialize_seq(
        self,
        _len: Option<usize>,
    ) -> std::prelude::v1::Result<Self::SerializeSeq, Self::Error> {
        write!(self.writer, "(").map_err(Error::Io)?;
        Ok(self)
    }

    fn serialize_tuple(
        self,
        len: usize,
    ) -> std::prelude::v1::Result<Self::SerializeTuple, Self::Error> {
        self.serialize_seq(Some(len))
    }

    fn serialize_tuple_struct(
        self,
        _name: &'static str,
        len: usize,
    ) -> std::prelude::v1::Result<Self::SerializeTupleStruct, Self::Error> {
        self.serialize_seq(Some(len))
    }

    fn serialize_tuple_variant(
        self,
        _name: &'static str,
        _variant_index: u32,
        variant: &'static str,
        _len: usize,
    ) -> std::prelude::v1::Result<Self::SerializeTupleVariant, Self::Error> {
        write!(self.writer, "(").map_err(Error::Io)?;
        variant.serialize(&mut *self)?;
        write!(self.writer, ":(").map_err(Error::Io)?;
        Ok(self)
    }

    fn serialize_map(
        self,
        len: Option<usize>,
    ) -> std::prelude::v1::Result<Self::SerializeMap, Self::Error> {
        self.serialize_seq(len)
    }

    fn serialize_struct(
        self,
        _name: &'static str,
        len: usize,
    ) -> std::prelude::v1::Result<Self::SerializeStruct, Self::Error> {
        self.serialize_seq(Some(len))
    }

    fn serialize_struct_variant(
        self,
        name: &'static str,
        variant_index: u32,
        variant: &'static str,
        len: usize,
    ) -> std::prelude::v1::Result<Self::SerializeStructVariant, Self::Error> {
        self.serialize_tuple_variant(name, variant_index, variant, len)
    }
}

impl<W: std::io::Write> ser::SerializeSeq for &mut Serializer<W> {
    type Ok = ();
    type Error = Error;

    fn serialize_element<T>(&mut self, value: &T) -> Result<()>
    where
        T: ?Sized + Serialize,
    {
        value.serialize(&mut **self)?;
        write!(self.writer, ",").map_err(Error::Io)
    }

    fn end(self) -> Result<()> {
        write!(self.writer, ")").map_err(Error::Io)
    }
}

impl<W: std::io::Write> ser::SerializeTuple for &mut Serializer<W> {
    type Ok = ();
    type Error = Error;

    fn serialize_element<T>(&mut self, value: &T) -> Result<()>
    where
        T: ?Sized + Serialize,
    {
        value.serialize(&mut **self)?;
        write!(self.writer, ",").map_err(Error::Io)
    }

    fn end(self) -> Result<()> {
        write!(self.writer, ")").map_err(Error::Io)
    }
}

impl<W: std::io::Write> ser::SerializeTupleStruct for &mut Serializer<W> {
    type Ok = ();
    type Error = Error;

    fn serialize_field<T>(&mut self, value: &T) -> Result<()>
    where
        T: ?Sized + Serialize,
    {
        value.serialize(&mut **self)?;
        write!(self.writer, ",").map_err(Error::Io)
    }

    fn end(self) -> Result<()> {
        write!(self.writer, ")").map_err(Error::Io)
    }
}

impl<W: std::io::Write> ser::SerializeTupleVariant for &mut Serializer<W> {
    type Ok = ();
    type Error = Error;

    fn serialize_field<T>(&mut self, value: &T) -> Result<()>
    where
        T: ?Sized + Serialize,
    {
        value.serialize(&mut **self)?;
        write!(self.writer, ",").map_err(Error::Io)
    }

    fn end(self) -> Result<()> {
        write!(self.writer, "))").map_err(Error::Io)
    }
}

impl<W: std::io::Write> ser::SerializeMap for &mut Serializer<W> {
    type Ok = ();
    type Error = Error;

    fn serialize_key<T>(&mut self, key: &T) -> std::prelude::v1::Result<(), Self::Error>
    where
        T: ?Sized + Serialize,
    {
        key.serialize(&mut **self)?;
        write!(self.writer, ":").map_err(Error::Io)
    }

    fn serialize_value<T>(&mut self, value: &T) -> std::prelude::v1::Result<(), Self::Error>
    where
        T: ?Sized + Serialize,
    {
        value.serialize(&mut **self)?;
        write!(self.writer, ",").map_err(Error::Io)
    }

    fn end(self) -> std::prelude::v1::Result<Self::Ok, Self::Error> {
        write!(self.writer, ")").map_err(Error::Io)
    }
}

impl<W: std::io::Write> ser::SerializeStruct for &mut Serializer<W> {
    type Ok = ();
    type Error = Error;

    fn serialize_field<T>(
        &mut self,
        key: &'static str,
        value: &T,
    ) -> std::prelude::v1::Result<(), Self::Error>
    where
        T: ?Sized + Serialize,
    {
        key.serialize(&mut **self)?;
        write!(self.writer, ":").map_err(Error::Io)?;
        value.serialize(&mut **self)?;
        write!(self.writer, ",").map_err(Error::Io)
    }

    fn end(self) -> std::prelude::v1::Result<Self::Ok, Self::Error> {
        write!(self.writer, ")").map_err(Error::Io)
    }
}

impl<W: std::io::Write> ser::SerializeStructVariant for &mut Serializer<W> {
    type Ok = ();
    type Error = Error;

    fn serialize_field<T>(
        &mut self,
        key: &'static str,
        value: &T,
    ) -> std::prelude::v1::Result<(), Self::Error>
    where
        T: ?Sized + Serialize,
    {
        key.serialize(&mut **self)?;
        write!(self.writer, ":").map_err(Error::Io)?;
        value.serialize(&mut **self)?;
        write!(self.writer, ",").map_err(Error::Io)
    }

    fn end(self) -> std::prelude::v1::Result<Self::Ok, Self::Error> {
        write!(self.writer, "))").map_err(Error::Io)
    }
}
