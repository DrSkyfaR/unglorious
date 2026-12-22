//! Descriptors read from a real GMMK PRO ISO (320F:5046, version 0.07).

use hidraw_io::descriptor::parse;

fn bytes(hex: &str) -> Vec<u8> {
    let digits: Vec<u8> = hex.bytes().filter(u8::is_ascii_hexdigit).collect();
    digits
        .chunks(2)
        .map(|pair| u8::from_str_radix(std::str::from_utf8(pair).unwrap(), 16).unwrap())
        .collect()
}

const CONFIGURATION: &str = "0601ff0901a1018507150026ff000920750896ff00b102c0";
const EVENTS: &str = "0600ff0a00ffa1018504150026ff00093075089508810209319102c005010902a10185010901a1
000509190129051500250175019505810275019503810105010930093116018026ff7f75109502810609381581257f7508950
18106050c0a380295018106c0c0050c0901a101850319002aff02150026ff7f751095038100750895018101c00600ff0901a1
018506150026ff000930950375088102c005010906a101850a050719e029e7150025017501950881021900296715002501750
1956881021987298b0990099115002501750195078102750195018101c0";

#[test]
fn configuration_interface() {
    let parsed = parse(&bytes(CONFIGURATION));
    assert_eq!(parsed.len(), 1);
    assert_eq!((parsed[0].usage_page, parsed[0].usage), (0xFF01, 1));
    assert_eq!(parsed[0].feature.get(&7), Some(&255));
    assert!(parsed[0].input.is_empty());
}

#[test]
fn event_interface_also_carries_key_presses() {
    let parsed = parse(&bytes(EVENTS));
    let usages: Vec<_> = parsed.iter().map(|c| (c.usage_page, c.usage)).collect();
    assert_eq!(
        usages,
        [(0xFF00, 0xFF00), (1, 2), (0x0C, 1), (0xFF00, 1), (1, 6)]
    );
    assert_eq!(parsed[0].input.get(&4), Some(&8));
    assert_eq!(parsed[0].output.get(&4), Some(&8));
    assert_eq!(parsed[4].input.get(&10), Some(&15));
}

#[test]
fn damaged_descriptors_do_not_panic() {
    let full = bytes(EVENTS);
    for end in 0..full.len() {
        parse(&full[..end]);
    }
    for seed in 0..=255u8 {
        let noise: Vec<u8> = (0..200u8)
            .map(|i| i.wrapping_mul(167).wrapping_add(seed))
            .collect();
        parse(&noise);
    }
    // Size and count at their maximum, used twice.
    let huge = parse(&bytes("a101 77ffffffff 97ffffffff 8102 8102 c0"));
    assert_eq!(huge.len(), 1);
}
