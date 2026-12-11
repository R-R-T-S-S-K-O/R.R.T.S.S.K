INCLUDE memory.x

ENTRY(_start)

SECTIONS
{
    .picobin ORIGIN(FLASH) : {
        KEEP(*(.picobin_block))
    } > FLASH

    .text : {
        KEEP(*(.text._start))

        *(.text .text.*)

        *(.rodata .rodata.*)

        . = ALIGN(4);
    } > FLASH

    _sidata = LOADADDR(.data);

    .data : {
        . = ALIGN(4);
        _sdata = .;
        
        *(.data .data.*)
        
        . = ALIGN(4);
        _edata = .;
    } > RAM AT > FLASH

    .bss : {
        . = ALIGN(4);
        _sbss = .;
        
        *(.bss .bss.*)
        *(COMMON)
        
        . = ALIGN(4);
        _ebss = .;
    } > RAM

    .stack (NOLOAD) : ALIGN(16) {
        _stack_bottom = .;
        . += 8192;
        _stack_top = .;
    } > RAM
}
