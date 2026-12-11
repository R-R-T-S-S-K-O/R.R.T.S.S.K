.include "image.S"

.section .text._start, "ax"
.global _start
.type _start, @function
.balign 4

_start:
    .option arch, +zicsr /* Enable Zicsr extension for CSR instruction */
    /* Disable Machine-level Interrupt (MIE bit 3 in mstatus) during bootstarp */
    csrc mstatus, 0x8

    .option push
    .option norelax

    la sp, _stack_top

    .option pop

    la t0, _sbss /* Load BSS section start address in RAM */
    la t1, _ebss /* Load BSS section end address in RAM */

1:
    bgeu t0, t1, 2f
    sw zero, 0(t0)
    addi t0, t0, 4
    j 1b

/*
 * Copies initialized global/static variables from non-volatile Flash (XIP)
 * source address (_sidata) to their target runtime destination in RAM (_sdata).
 */
2:
    la t0, _sidata /* Source address in Flash (Read-Only initialization image) */
    la t1, _sdata  /* Destination start address in RAM */
    la t2, _edata  /* Destination end address in RAM */

/*
 * Iteratively copies 32-bit words of pre-initialized static/global variables
 * from non-volatile Flash storage into SRAM execution memory.
 */
3:
    /* Exit condition: If RAM destination pointer (t1) >= RAM end (t2), jump to label 4 */
    bgeu t1, t2, 4f
    /* Load a 32-bit word from Flash source (_sidata) */
    lw t3, 0(t0)
    /* Store the 32-bit word into RAM destination (_sdata) */
    sw t3, 0(t1)
    /* Advance Flash source pointer by 4 bytes */
    addi t0, t0, 4
    /* Advance RAM destination pointer by 4 bytes */
    addi t1, t1, 4
    /* Loop back to label 3 */
    j 3b

/* 

 * Jumps to the `_early_init` function in Rust.
 */
4:
    jal _early_init

/* 
 * Catches execution if `_setup` unexpectedly returns or diverges.
 * Places the processor into Wait For Interrupt (WFI) low-power state.
 */
5:
    wfi
    j 5b
.size _start, . - _start