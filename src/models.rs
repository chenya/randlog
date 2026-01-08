use crate::error::{IpPoolError, IpRangeError, RandLogError};
use rand::{Rng, seq::IndexedRandom};
use std::net::Ipv4Addr;
use std::str::FromStr;

/// HTTP request paths commonly found in nginx logs
pub struct HttpPaths;

macro_rules! define_paths {
    ( $( ($m:expr, $w:expr) ),* $(,)? ) => {
        pub const PATHS_WEIGHTS: &'static [(&'static str, u32)] = &[
            $( ($m, $w), )*
        ];
        pub const PATHS: &'static [&'static str] = &[
            $( $m, )*
        ];
    };
}

impl HttpPaths {
    define_paths![
        ("/", 1783),
        ("/index.html", 713),
        ("/home", 267),
        ("/favicon.ico", 535),
        ("/robots.txt", 89),
        ("/sitemap.xml", 89),
        ("/css/main.css", 891),
        ("/js/app.js", 891),
        ("/images/logo.png", 535),
        ("/assets/img/banner.jpg", 267),
        ("/api/v1/users", 357),
        ("/api/v1/users/123", 89),
        ("/api/v1/login", 267),
        ("/api/v1/logout", 89),
        ("/login", 357),
        ("/logout", 53),
        ("/signup", 178),
        ("/signup/confirm", 36),
        ("/dashboard", 267), // 267 -> shown as 267 for consistency
        ("/admin", 107),
        ("/admin/login", 71),
        ("/wp-login.php", 36),
        ("/wp-admin/", 36),
        ("/xmlrpc.php", 18),
        ("/blog/", 178),
        ("/blog/2025/08/01/example-post", 53),
        ("/contact", 107),
        ("/about", 107),
        ("/privacy", 36),
        ("/terms", 36),
        ("/search", 143),
        ("/api/v1/search", 89),
        ("/cart", 178),
        ("/checkout", 143),
        ("/order/confirm", 71),
        ("/payment/charge", 53),
        ("/webhook/stripe", 36),
        ("/health", 89),
        ("/status", 53),
        ("/metrics", 36),
        ("/socket.io/", 71),
        ("/ws", 36),
        ("/static/fonts/Roboto.woff2", 53),
        ("/uploads/2025/11/photo.jpg", 36),
        ("/404.html", 89),
        ("/500.html", 18),
        ("/.well-known/security.txt", 9),
        ("/.well-known/acme-challenge/XYZ", 9),
        ("/api/v1/products/456/reviews", 71),
        ("/api/v1/products", 178),
    ];

    pub fn random(rng: &mut impl Rng) -> &'static str {
        Self::PATHS
            .choose(rng)
            .expect("PATHS should never be empty")
    }

    /// Choose a random path using weighted distribution
    pub fn random_weighted(rng: &mut impl Rng) -> &'static str {
        Self::PATHS_WEIGHTS
            .choose_weighted(rng, |item| item.1)
            .unwrap()
            .0
    }
}

/// HTTP status codes commonly found in nginx logs
pub struct HttpStatusCodes;

macro_rules! define_status_codes {
    ( $( ($m:expr, $w:expr) ),* $(,)? ) => {
        pub const CODES_WEIGHTS: &'static [(u16, u32)]  = &[
            $( ($m, $w), )*
        ];
        pub const CODES: &'static [u16] = &[
            $( $m, )*
        ];
    };
}

impl HttpStatusCodes {
    define_status_codes![
        // 1xx Informational (rare in access logs)
        (100, 1),
        (101, 5),
        (102, 1),
        (103, 1),
        // 2xx Success (200 is dominant)
        (200, 7000),
        (201, 20),
        (202, 10),
        (203, 5),
        (204, 200),
        (205, 2),
        (206, 50),
        (207, 2),
        (208, 2),
        (226, 2),
        // 3xx Redirection
        (300, 10),
        (301, 200),
        (302, 200),
        (303, 10),
        (304, 600),
        (305, 1),
        (306, 1),
        (307, 50),
        (308, 50),
        // 4xx Client Error
        (400, 100),
        (401, 150),
        (403, 50),
        (404, 1200),
        (405, 5),
        (408, 30),
        (409, 10),
        (415, 20),
        (422, 40),
        (429, 25),
        (444, 5),
        (499, 5),
        // 5xx Server Error
        (500, 10),
        (501, 1),
        (502, 30),
        (503, 40),
        (504, 20),
    ];

    pub fn random(rng: &mut impl Rng) -> u16 {
        *Self::CODES
            .choose(rng)
            .expect("CODES should never be empty")
    }
    /// Choose a random status code using weighted distribution
    pub fn random_weighted(rng: &mut impl Rng) -> u16 {
        Self::CODES_WEIGHTS
            .choose_weighted(rng, |item| item.1)
            .unwrap()
            .0
    }
}

/// HTTP methods commonly found in nginx logs, with realistic frequency weights
pub struct HttpMethods;

macro_rules! define_methods {
    ( $( ($m:expr, $w:expr) ),* $(,)? ) => {
        pub const METHODS_WEIGHTS: &'static [(&'static str, u32)] = &[
            $( ($m, $w), )*
        ];
        pub const METHODS: &'static [&'static str] = &[
            $( $m, )*
        ];
    };
}

impl HttpMethods {
    define_methods![
        ("GET", 44),
        ("POST", 29),
        ("DELETE", 13),
        ("PUT", 8),
        ("HEAD", 2),
        ("PATCH", 2),
        ("OPTIONS", 2),
    ];

    /// Choose a random method using weighted distribution
    pub fn random_weighted(rng: &mut impl Rng) -> &'static str {
        Self::METHODS_WEIGHTS
            .choose_weighted(rng, |item| item.1)
            .unwrap()
            .0
    }

    /// Choose a random method uniformly
    pub fn random(rng: &mut impl Rng) -> &'static str {
        Self::METHODS
            .choose(rng)
            .expect("METHODS should never be empty")
    }
}

/// Ip addresses range
pub struct IpRange {
    start: Ipv4Addr,
    end: Ipv4Addr,
}

impl IpRange {
    fn contains(&self, addr: &Ipv4Addr) -> bool {
        let start: u32 = self.start.into();
        let end: u32 = self.end.into();
        let check: u32 = (*addr).into();

        check >= start && check <= end
    }

    fn from_cidr(network: Ipv4Addr, prefix_len: u8) -> Result<Self, IpRangeError> {
        if prefix_len > 32 {
            return Err(IpRangeError::PrefixLengthError);
        }

        let network_u32: u32 = network.into();
        let mask = if prefix_len == 0 {
            0
        } else {
            u32::MAX << (32 - prefix_len)
        };

        let start = network_u32 & mask;
        let end = start | !mask;

        Ok(Self {
            start: Ipv4Addr::from(start),
            end: Ipv4Addr::from(end),
        })
    }

    fn size(&self) -> u32 {
        let start: u32 = self.start.into();
        let end: u32 = self.end.into();
        let range_size = end - start;
        // u32 overflow guard
        if range_size < u32::MAX {
            return range_size + 1;
        }
        range_size
    }

    fn random(&self, rng: &mut impl Rng) -> Ipv4Addr {
        let start: u32 = self.start.into();
        let end: u32 = self.end.into();
        let in_range = rng.random_range(start..=end);
        Ipv4Addr::from(in_range)
    }
}

impl std::fmt::Display for IpRange {
    fn fmt(&self, formatter: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        write!(formatter, "IpRange({} - {})", self.start, self.end)
    }
}

impl FromStr for IpRange {
    type Err = IpRangeError;
    fn from_str(ip_range: &str) -> Result<Self, Self::Err> {
        if ip_range.is_empty() {
            return Err(IpRangeError::Empty);
        }
        let (ip, netmask) = ip_range
            .split_once("/")
            .ok_or(IpRangeError::IpWithMaskError)?;

        let ipv4 = ip
            .parse::<Ipv4Addr>()
            .map_err(|e| IpRangeError::IpParseError(e))?;

        let mask = netmask
            .parse::<u8>()
            .map_err(|e| IpRangeError::MaskParseError(e))?;

        Self::from_cidr(ipv4, mask)
    }
}

/// Pool of randomly generated IP addresses for log generation
pub struct IpAddressPool {
    addresses: Vec<Ipv4Addr>,
}

impl IpAddressPool {
    /// Generate a pool of random IP addresses
    pub fn new(size: u32, iprange: &str) -> Result<Self, RandLogError> {
        let mut rng = rand::rng();
        let ip_range = match iprange.is_empty() {
            true => "0.0.0.0/0".parse::<IpRange>(),
            false => iprange.parse::<IpRange>(),
        }?;

        let addresses = (0..size).map(|_| ip_range.random(&mut rng)).collect();

        Ok(Self { addresses })
    }

    /// Pick a random IP from the pool
    pub fn random(&self, rng: &mut impl Rng) -> Result<Ipv4Addr, RandLogError> {
        self.addresses
            .choose(rng)
            .copied()
            .ok_or(IpPoolError::Empty.into())
    }
}

impl Default for IpAddressPool {
    fn default() -> Self {
        Self::new(50, "0.0.0.0/0").unwrap()
    }
}
