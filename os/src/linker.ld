OUTPUT_ARCH(riscv)
ENTRY(_start)
BASE_ADDRESS = 0x80200000;
SECTIONS {
    . = BASE_ADDRESS;
    skernel = .;
    stext = .;
    .text : {
        KEEP(*(.text.entry))
        . = ALIGN(4K);
        strampoline = .;
        KEEP(*(.text.trampoline))
        . = ALIGN(4K);
        *(.text .text.*)
    }
    . = ALIGN(4K);
    etext = .;
    srodata = .;
    .rodata : { *(.rodata .rodata.*) *(.srodata .srodata.*) }
    . = ALIGN(4K);
    erodata = .;
    sdata = .;
    .data : { *(.data .data.*) *(.sdata .sdata.*) *(.got .got.*) }
    . = ALIGN(4K);
    edata = .;
    sbss_with_stack = .;
    .bss (NOLOAD) : {
        *(.bss.stack)
        sbss = .;
        *(.bss .bss.*) *(.sbss .sbss.*) *(COMMON)
    }
    . = ALIGN(4K);
    ebss = .;
    ekernel = .;
    /DISCARD/ : { *(.eh_frame .eh_frame.*) }
}