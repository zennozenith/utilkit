//! CIDR blocks, for example to describe trusted reverse proxies.
//!
//! IPv4-mapped IPv6 addresses (`::ffff:10.0.0.1`), as reported by dual-stack
//! listeners, match IPv4 blocks.
//!
//! ```
//! use utilkit::net::Cidr;
//!
//! let private: Cidr = "10.0.0.0/8".parse()?;
//! assert!(private.contains("::ffff:10.1.2.3".parse().expect("valid ip")), "mapped");
//! # Ok::<(), utilkit::net::ParseCidrError>(())
//! ```

use std::{
    fmt,
    net::{IpAddr, Ipv4Addr, Ipv6Addr},
    str::FromStr,
};

const MAPPED_PREFIX_BITS: u8 = 96;

/// Why a CIDR block could not be created.
#[derive(Debug, Clone, PartialEq, Eq, thiserror::Error)]
#[non_exhaustive]
pub enum ParseCidrError {
    /// The `/` separator is absent.
    #[error("{0:?} is not in address/prefix notation")]
    MissingPrefix(String),
    /// The address cannot be parsed.
    #[error("invalid IP address: {0:?}")]
    Address(String),
    /// The prefix is not a number.
    #[error("invalid prefix length: {0:?}")]
    Prefix(String),
    /// The prefix is longer than the address.
    #[error("prefix length {prefix} exceeds the maximum of {max}")]
    PrefixTooLong {
        /// The requested length.
        prefix: u8,
        /// The maximum for the address family.
        max: u8,
    },
}

/// One CIDR block, such as `10.0.0.0/8` or `2001:db8::/32`.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub struct Cidr {
    network: IpAddr,
    prefix: u8,
}

impl Cidr {
    /// Creates a block. Host bits in `address` are ignored when matching.
    ///
    /// An IPv4-mapped block with a prefix of at least 96 is stored as IPv4.
    ///
    /// # Errors
    ///
    /// Returns [`ParseCidrError::PrefixTooLong`] if the prefix does not fit.
    pub const fn new(address: IpAddr, prefix: u8) -> Result<Self, ParseCidrError> {
        let max = if address.is_ipv4() { 32 } else { 128 };
        if prefix > max {
            return Err(ParseCidrError::PrefixTooLong { prefix, max });
        }
        let canonical = address.to_canonical();
        // CHECK:
        // error: this sequence of operators looks suspiciously like a bug
        //   --> src/net.rs:66:12
        //    |
        // 66 |         if address.is_ipv6() && canonical.is_ipv4() && prefix >= MAPPED_PREFIX_BITS {
        //    |            ^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^ help: did you mean: `address.is_ipv6() && canonical.is_ipv6()`
        //    |
        //    = help: for further information visit https://rust-lang.github.io/rust-clippy/rust-1.100.0/index.html#suspicious_operation_groupings
        //    = note: `-D clippy::suspicious-operation-groupings` implied by `-D clippy::nursery`
        //    = help: to override `-D clippy::nursery` add `#[allow(clippy::suspicious_operation_groupings)]`
        #[expect(clippy::suspicious_operation_groupings, reason = "See comment")]
        if address.is_ipv6() && canonical.is_ipv4() && prefix >= MAPPED_PREFIX_BITS {
            let prefix = prefix.saturating_sub(MAPPED_PREFIX_BITS);
            return Ok(Self {
                network: canonical,
                prefix,
            });
        }
        Ok(Self {
            network: address,
            prefix,
        })
    }

    /// The address the block was created with, after mapping.
    pub const fn address(&self) -> IpAddr {
        self.network
    }

    /// The prefix length in bits.
    pub const fn prefix(&self) -> u8 {
        self.prefix
    }

    /// Whether `ip` belongs to this block.
    pub fn contains(&self, ip: IpAddr) -> bool {
        match (self.network, ip.to_canonical()) {
            (IpAddr::V4(network), IpAddr::V4(ip)) => mask_v4(network, self.prefix) == mask_v4(ip, self.prefix),
            (IpAddr::V6(network), IpAddr::V6(ip)) => mask_v6(network, self.prefix) == mask_v6(ip, self.prefix),
            (IpAddr::V4(_), IpAddr::V6(_)) | (IpAddr::V6(_), IpAddr::V4(_)) => false,
        }
    }
}

impl FromStr for Cidr {
    type Err = ParseCidrError;

    fn from_str(input: &str) -> Result<Self, Self::Err> {
        let (address, prefix) = input
            .split_once('/')
            .ok_or_else(|| ParseCidrError::MissingPrefix(input.to_owned()))?;
        let address = address
            .trim()
            .parse()
            .map_err(|_| ParseCidrError::Address(address.to_owned()))?;
        let prefix = prefix
            .trim()
            .parse()
            .map_err(|_| ParseCidrError::Prefix(prefix.to_owned()))?;
        Self::new(address, prefix)
    }
}

impl fmt::Display for Cidr {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(f, "{}/{}", self.network, self.prefix)
    }
}

#[cfg(feature = "serde")]
impl serde::Serialize for Cidr {
    fn serialize<S: serde::Serializer>(&self, serializer: S) -> Result<S::Ok, S::Error> {
        serializer.collect_str(self)
    }
}

#[cfg(feature = "serde")]
impl<'de> serde::Deserialize<'de> for Cidr {
    fn deserialize<D: serde::Deserializer<'de>>(deserializer: D) -> Result<Self, D::Error> {
        String::deserialize(deserializer)?
            .parse()
            .map_err(serde::de::Error::custom)
    }
}

fn mask_v4(ip: Ipv4Addr, prefix: u8) -> u32 {
    // A shift of 32 overflows, which correctly yields an empty mask for `/0`.
    let shift = 32_u32.saturating_sub(u32::from(prefix));
    u32::from(ip) & u32::MAX.checked_shl(shift).unwrap_or(0)
}

fn mask_v6(ip: Ipv6Addr, prefix: u8) -> u128 {
    let shift = 128_u32.saturating_sub(u32::from(prefix));
    u128::from(ip) & u128::MAX.checked_shl(shift).unwrap_or(0)
}

#[cfg(test)]
mod tests {
    use std::net::IpAddr;

    use super::Cidr;

    fn contains(block: &str, address: &str) -> bool {
        let block: Cidr = block.parse().expect("valid cidr");
        let address: IpAddr = address.parse().expect("valid ip");
        block.contains(address)
    }

    #[test]
    fn containment_respects_prefix() {
        assert!(contains("10.0.0.0/8", "10.1.2.3"), "inside v4");
        assert!(!contains("10.0.0.0/8", "11.1.2.3"), "outside v4");
        assert!(contains("2001:db8::/32", "2001:db8::1"), "inside v6");
        assert!(!contains("2001:db8::/32", "2001:db9::1"), "outside v6");
    }

    #[test]
    fn families_never_mix() {
        assert!(contains("0.0.0.0/0", "203.0.113.9"), "all of v4");
        assert!(!contains("0.0.0.0/0", "::1"), "v6 is excluded");
    }

    #[test]
    fn mapped_block_keeps_its_width() {
        assert!(contains("::ffff:10.0.0.0/104", "10.9.9.9"), "same as 10.0.0.0/8");
    }

    #[test]
    fn invalid_input_is_rejected() {
        for input in ["10.0.0.0/33", "::/129", "10.0.0.0", "x/8", "10.0.0.0/x"] {
            assert!(input.parse::<Cidr>().is_err(), "accepted {input:?}");
        }
    }
}
