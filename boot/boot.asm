; Multibootヘッダ用定数
MBALIGN  equ  1 << 0
MEMINFO  equ  1 << 1
MBFLAGS  equ  MBALIGN | MEMINFO
MAGIC    equ  0x1BADB002
CHECKSUM equ -(MAGIC + MBFLAGS)

; GRUBが読み取るMultibootヘッダ
section .multiboot
align 4
    dd MAGIC
    dd MBFLAGS
    dd CHECKSUM

; 16KiBのスタック領域を確保
section .bss
align 16
    stack_bottom:
        resb 16384
    stack_top:

; カーネルのエントリポイント
section .text
global _start:function (_start.end - _start)
_start:
    mov esp, stack_top
    extern kernel_main
    call kernel_main
    cli
.hang: hlt
    jmp .hang
.end:
