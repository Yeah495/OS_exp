
OUTPUT_ARCH(riscv)
ENTRY(_start)

BASE_ADDRESS = 0x80400000;

SECTIONS
{
    . = BASE_ADDRESS;

    /* 代码段：可读、可执行 */
    .text : {
        *(.text.entry)
        *(.text .text.*)
    }

    /* 关键：与代码段隔离，按4KB对齐 */
    . = ALIGN(0x1000);

    /* 只读数据段 */
    .rodata : {
        *(.rodata .rodata.*)
        *(.srodata .srodata.*)
    }

    /* 数据段与只读段隔离 */
    . = ALIGN(0x1000);

    /* 可读、可写数据段 */
    .data : {
        *(.data .data.*)
        *(.sdata .sdata.*)
    }

    . = ALIGN(0x1000);

    /* BSS段 */
    .bss : {
        start_bss = .;
        *(.bss .bss.*)
        *(.sbss .sbss.*)
        *(COMMON)
        end_bss = .;
    }

    /DISCARD/ : {
        *(.eh_frame)
        *(.debug*)
    }
}
