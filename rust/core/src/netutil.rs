//! Python `ipaddress` checks: `ip_address(x) in ip_network(range)` with strict networks.

use std::net::IpAddr;

/// None when `range` is not a valid strict network (Python raises ValueError).
pub fn parse_network(range: &str) -> Option<(IpAddr, u8)> {
    let (addr, prefix) = match range.split_once('/') {
        Some((a, p)) => (a, Some(p)),
        None => (range, None),
    };
    let ip: IpAddr = addr.parse().ok()?;
    let max = if ip.is_ipv4() { 32 } else { 128 };
    let prefix: u8 = match prefix {
        None => max,
        Some(p) if !p.is_empty() && p.chars().all(|c| c.is_ascii_digit()) => {
            p.parse().ok().filter(|n| *n <= max)?
        }
        Some(p) if ip.is_ipv4() => netmask_prefix(p)?,
        Some(_) => return None,
    };
    if masked(ip, prefix) != ip {
        return None;
    }
    Some((ip, prefix))
}

fn netmask_prefix(mask: &str) -> Option<u8> {
    let m: std::net::Ipv4Addr = mask.parse().ok()?;
    let bits = u32::from(m);
    let ones = bits.leading_ones();
    if bits.checked_shl(ones).unwrap_or(0) == 0 {
        Some(ones as u8)
    } else {
        None
    }
}

pub fn masked(ip: IpAddr, prefix: u8) -> IpAddr {
    match ip {
        IpAddr::V4(v) => {
            let m = if prefix == 0 {
                0
            } else {
                u32::MAX << (32 - prefix)
            };
            IpAddr::V4((u32::from(v) & m).into())
        }
        IpAddr::V6(v) => {
            let m = if prefix == 0 {
                0
            } else {
                u128::MAX << (128 - prefix)
            };
            IpAddr::V6((u128::from(v) & m).into())
        }
    }
}

/// `ip_address(addr) in ip_network(range)`; None when the network is invalid.
pub fn ip_in_network(addr: IpAddr, range: &str) -> Option<bool> {
    let (net, prefix) = parse_network(range)?;
    if net.is_ipv4() != addr.is_ipv4() {
        return Some(false);
    }
    Some(masked(addr, prefix) == net)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn strict_networks() {
        let a: IpAddr = "10.1.2.3".parse().unwrap();
        assert_eq!(ip_in_network(a, "10.0.0.0/8"), Some(true));
        assert_eq!(ip_in_network(a, "10.0.0.1/8"), None);
        assert_eq!(ip_in_network(a, "10.1.2.3"), Some(true));
        assert_eq!(ip_in_network(a, "192.168.0.0/16"), Some(false));
        assert_eq!(ip_in_network(a, "::/0"), Some(false));
    }
}
