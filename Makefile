
TARGET := i686-unknown-none
RUST_ELF := target/$(TARGET)/debug/kfs
BOOT_OBJ := build/boot.o
KERNEL := build/kernel.elf
ISO_DIR := build/isodir
ISO := build/kfs.iso

.PHONY: all kernel run iso run-iso clean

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

iso: kernel
	mkdir -p $(ISO_DIR)/boot/grub
	cp build/kernel.elf $(ISO_DIR)/boot/kernel.elf
	cp grub/grub.cfg $(ISO_DIR)/boot/grub/grub.cfg
	docker run --rm --platform linux/amd64 \
		-v "$(CURDIR):/work" -w /work kfs-grub \
		grub-mkrescue -o $(ISO) $(ISO_DIR)

run-iso: iso
	qemu-system-i386 \
		-accel tcg \
		-m 128M \
		-boot order=d \
		-cdrom $(ISO) \
		-no-reboot

clean:
	cargo clean
	rm -rf build
