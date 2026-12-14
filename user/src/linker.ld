OUTPUT_ARCH(riscv)
ENTRY(_start)
BASE_ADDRESS = 0x0;
PHDRS {
    text PT_LOAD FLAGS(5);
    rodata PT_LOAD FLAGS(4);
    data PT_LOAD FLAGS(6);
}
SECTIONS {
    . = BASE_ADDRESS;
    .text : { KEEP(*(.text.entry)) *(.text .text.*) } :text
    . = ALIGN(4K);
    .rodata : { *(.rodata .rodata.*) *(.srodata .srodata.*) } :rodata
    . = ALIGN(4K);
    .data : { *(.data .data.*) *(.sdata .sdata.*) *(.got .got.*) } :data
    .bss (NOLOAD) : {
        start_bss = .;
        *(.bss .bss.*) *(.sbss .sbss.*) *(COMMON)
        end_bss = .;
    } :data
    /DISCARD/ : { *(.eh_frame .eh_frame.*) *(.debug*) }
}