use bedrock_network_core::ProtoCodec;
use bedrock_network_version_v800::types::Color;
use std::io::Cursor;

#[test]
fn argb_color_round_trips_known_wire_values() {
    // The packed ARGB integer is little-endian on the wire: B, G, R, A.
    for bytes in [
        [0x00, 0x00, 0x00, 0x00], // Stock player-list default.
        [0x03, 0x02, 0x01, 0xff],
        [0x80, 0x40, 0x20, 0xff],
        [0x01, 0xff, 0x02, 0x10],
        [0xff, 0xff, 0xff, 0xff],
    ] {
        let mut input = Cursor::new(bytes);
        let color = Color::deserialize(&mut input).expect("valid ARGB color must decode");
        assert_eq!(input.position(), 4);
        assert_eq!(color.size_hint(), 4);
        let mut output = Vec::new();
        color
            .serialize(&mut output)
            .expect("valid ARGB color must encode");
        assert_eq!(output, bytes, "wire channels must survive a round trip");
    }
}

#[test]
fn argb_color_maps_channels_to_known_wire_order() {
    let bytes = [0xb1, 0x42, 0xc3, 0x74];
    let expected = Color {
        r: 0xc3,
        g: 0x42,
        b: 0xb1,
        a: 0x74,
    };
    let decoded = Color::deserialize(&mut Cursor::new(bytes)).expect("valid color must decode");
    assert_eq!(decoded, expected);

    let mut output = Vec::new();
    expected
        .serialize(&mut output)
        .expect("valid color must encode");
    assert_eq!(output, bytes);
}
