
TARGET := i686-unknown-none
RUST_ELF := target/$(TARGET)/debug/kfs
BOOT_OBJ := build/boot.o
KERNEL := build/kernel.elf

.PHONY: all kernel run clean

all: kernel

$(BOOT_OBJ): boot/boot.asm
	mkdir -p build
	nasm -f elf32 $< -o $@

kernel: $(BOOT_OBJ) linker.ld
	cargo +nightly rustc --bin kfs --target $(TARGET) -- \
		-C relocation-model=static \
		-C link-arg=-Tlinker.ld \
		-C link-arg=$(BOOT_OBJ) \
		-C link-arg=--no-pie
	cp $(RUST_ELF) $(KERNEL)

run: kernel
	qemu-system-i386 -accel tcg -m 128M -kernel $(KERNEL)

clean:
	cargo clean
	rm -rf build
