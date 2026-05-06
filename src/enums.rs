use std::fmt;

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Country {
    Guatemala,
    Mexico,
    CostaRica,
    Colombia,
    Argentina,
    Chile,
    Peru,
    Uruguay,
    Paraguay,
    Bolivia,
    Nicaragua,
    Honduras,
    ElSalvador,
}

impl fmt::Display for Country {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        let code = match self {
            Country::Guatemala => "GT",
            Country::Mexico => "MX",
            Country::CostaRica => "CR",
            Country::Colombia => "CO",
            Country::Argentina => "AR",
            Country::Chile => "CL",
            Country::Peru => "PE",
            Country::Uruguay => "UY",
            Country::Paraguay => "PY",
            Country::Bolivia => "BO",
            Country::Nicaragua => "NI",
            Country::Honduras => "HN",
            Country::ElSalvador => "SV",
        };
        write!(f, "{}", code)
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Currency {
    USD,
    EUR,
    GTQ,
    MXN,
    CRC,
    COP,
    ARS,
    CLP,
    PEN,
    UYU,
    PYG,
    BOB,
    NIO,
    HNL,
    SVC,
}

impl fmt::Display for Currency {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(f, "{:?}", self)
    }
}
