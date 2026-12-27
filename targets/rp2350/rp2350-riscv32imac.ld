INCLUDE memory.x

REGION_ALIAS("RAM", SRAM0);

ENTRY(_start)
EXTERN(_start)
EXTERN(_picobin_block)

SECTIONS
{
    .picobin_block ORIGIN(FLASH) : ALIGN(4) {
        KEEP(*(.picobin_block))
        . = ALIGN(4);
    } > FLASH

    .text : ALIGN(4) {
        KEEP(*(.text._start))

        *(.text .text.*)

        *(.rodata .rodata.*)
        *(.srodata .srodata.*)

        . = ALIGN(4);
    } > FLASH

    .data : ALIGN(4) {
        _sdata = .;

        *(.data .data.*)
        *(.sdata .sdata.*)

        . = ALIGN(4);
        _edata = .;
    } > RAM AT > FLASH

    _sidata = LOADADDR(.data);

    .bss (NOLOAD) : ALIGN(4) {
        _sbss = .;

        *(.bss .bss.*)
        *(.sbss .sbss.*)
        *(COMMON)

        . = ALIGN(4);
        _ebss = .;
    } > RAM

    .stack (NOLOAD) : ALIGN(16) {
        _stack_bottom = .;
        . += 8192;
        . = ALIGN(16);
        _stack_top = .;
    } > RAM
}

ASSERT(SIZEOF(.picobin_block) > 0, "Missing .picobin_block section");
ASSERT((ADDR(.picobin_block) + SIZEOF(.picobin_block)) <= ORIGIN(FLASH) + 4096, ".picobin_block must fit within the first 4 KB of FLASH");
ASSERT((_sidata % 4) == 0 && (_sdata % 4) == 0 && (_edata % 4) == 0, ".data symbols must be 4-byte aligned");
ASSERT((_sbss % 4) == 0 && (_ebss % 4) == 0, ".bss symbols must be 4-byte aligned");
ASSERT((_stack_top % 16) == 0, "_stack_top must be 16-byte aligned");