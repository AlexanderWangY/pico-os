#![no_std]
#![no_main]

use core::panic::PanicInfo;

const PICOBIN_BLOCK_HEADER: u32 = 0xffffded3;
const PICOBIN_BLOCK_FOOTER: u32 = 0xab123579;

#[repr(C)]
struct ItemHeader {
    type_flags: u8,
    size_lo: u8,
    size_hi_or_data: u8,
    data: u8,
}

impl ItemHeader {
    const fn to_word(self) -> u32 {
        u32::from_le_bytes([
            self.type_flags,
            self.size_lo,
            self.size_hi_or_data,
            self.data,
        ])
    }
}

#[repr(C)]
struct LastItem {
    type_flags: u8,
    total_words_lo: u8,
    total_words_hi: u8,
    padding: u8,
}

#[repr(C)]
struct Block<const N: usize> {
    header: u32,
    items: [u32; N],
    last_item: LastItem,
    link: i32,
    footer: u32,
}

#[used]
#[unsafe(link_section = ".image_def")]
static IMAGE_DEF: Block<1> = Block {
    header: PICOBIN_BLOCK_HEADER,
    items: [ItemHeader {
        type_flags: 0x42,
        size_lo: 0x01,
        size_hi_or_data: 0x01,
        data: 0x11,
    }
    .to_word()],
    last_item: LastItem {
        type_flags: 0xff,
        total_words_lo: 0x01,
        total_words_hi: 0x00,
        padding: 0x00,
    },
    link: 0x00000000,
    footer: PICOBIN_BLOCK_FOOTER,
};

#[unsafe(no_mangle)]
#[unsafe(link_section = ".text.boot")]
pub extern "C" fn _start() -> ! {
    loop {}
}

#[panic_handler]
fn panic(_info: &PanicInfo) -> ! {
    loop {}
}
