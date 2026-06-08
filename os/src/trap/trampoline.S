.section .text.trampoline
.global strampoline
.align 12
strampoline:
    csrw sscratch, t0
    la t0, trap_handler
    csrw sscratch, t0
    # 这里处理具体的上下文保存与恢复
    # 为了保证逻辑完整，建议直接使用现有的 trap.S 逻辑替换
    # 下面仅作为占位，请确保你的 trampoline 段被 linker.ld 识别
    .align 12
    .global __restore
__restore:
    # 恢复上下文并回到用户态
    sret