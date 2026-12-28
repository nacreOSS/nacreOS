GCC ?= i686-elf-gcc
GDB ?= gdb
QEMU ?= qemu-system-i386
VGA ?= 0
SKIP_TESTFILES ?= 0
FILES = ./build/kernel.asm.o ./build/kernel.o ./build/gdt/gdt.o ./build/gdt/gdt.asm.o ./build/tasks/tss.o ./build/tasks/task.o ./build/tasks/task.asm.o ./build/tasks/process.o ./build/string/string.o ./build/terminal/console.o ./build/terminal/framebuffer_terminal.o ./build/tests/test.o $(patsubst src/tests/test_%.c,build/tests/test_%.o,$(wildcard src/tests/test_*.c)) ./build/fs/pathparser.o ./build/fs/file.o ./build/fs/fat/fat16.o ./build/idt/idt.asm.o ./build/idt/idt.o ./build/memory/memory.o ./build/tss/tss.asm.o ./build/io/io.asm.o ./build/memory/heap/heap.o ./build/memory/heap/kheap.o ./build/memory/paging/paging.o ./build/memory/paging/paging.asm.o ./build/disk/disk.o ./build/disk/streamer.o
GCC_INCLUDES = -I./src
GCC_COMMON_FLAGS = -g -ffreestanding -falign-jumps -falign-functions -falign-labels -falign-loops -fstrength-reduce -fomit-frame-pointer -finline-functions -Wno-unused-function -fno-builtin -Werror -Wno-unused-label -Wno-cpp -Wno-unused-parameter -nostdlib -nostartfiles -nodefaultlibs -Wall -O0 

RUSTC ?= rustc
RUST_TARGET ?= i686-unknown-linux-gnu
ABI_RLIB = ./build/abi/libnacreos_abi.rlib
ABI_EXTERN = --extern nacreos_abi=$(ABI_RLIB)
RUST_COMMON_FLAGS = --edition=2024 --crate-type lib --emit=obj --target $(RUST_TARGET) \
	-C panic=abort -C overflow-checks=off -C relocation-model=static -C no-redzone=yes \
	-C debuginfo=2

C_FORMAT_FILES := $(shell find src -type f \( -name '*.c' -o -name '*.h' \))
RUST_FORMAT_FILES := $(shell find src -type f -name '*.rs')

.PHONY: build clean format run run-debug FORCE

FORCE:

$(ABI_RLIB): ./src/abi/lib.rs ./src/abi/types.h
	mkdir -p ./build/abi
	$(RUSTC) --edition=2024 --crate-name nacreos_abi --crate-type rlib \
		--target $(RUST_TARGET) -C panic=abort -C relocation-model=static \
		-C no-redzone=yes -C debuginfo=2 -o $@ $<

./build/kernelfull.o: $(FILES)
	mkdir -p ./build
	i686-elf-ld -g -relocatable $(FILES) -o ./build/kernelfull.o
./bin/kernel.bin: $(FILES) ./build/kernelfull.o ./src/linker.ld
	mkdir -p ./bin ./build
	$(GCC) $(GCC_COMMON_FLAGS) -T ./src/linker.ld -o ./bin/kernel.bin -ffreestanding -O0 -nostdlib ./build/kernelfull.o
./build/linker-debug.ld: ./src/linker.ld
	mkdir -p ./build
	sed '/OUTPUT_FORMAT(binary)/d' $< > $@
./build/kernel-symbols.elf: ./build/kernelfull.o ./build/linker-debug.ld
	$(GCC) $(GCC_COMMON_FLAGS) -T ./build/linker-debug.ld -o $@ -ffreestanding -O0 -nostdlib ./build/kernelfull.o
./bin/boot.bin: ./src/boot/boot.asm ./bin/kernel.bin FORCE
	mkdir -p ./bin ./build
	sectors=$$((($$(wc -c < ./bin/kernel.bin) + 511) / 512)); \
		nasm -f bin -D KERNEL_SECTORS=$$sectors -D FORCE_VGA=$(VGA) ./src/boot/boot.asm -o ./bin/boot.bin
./build/kernel.asm.o: ./src/kernel.asm
	mkdir -p ./bin ./build
	nasm -f elf -g ./src/kernel.asm -o ./build/kernel.asm.o
./build/kernel.o: ./src/kernel.c ./src/kernel.h ./src/config.h ./src/tasks/tss.h ./src/tasks/task.h ./src/tasks/process.h ./src/terminal/console.h ./src/terminal/framebuffer_terminal.h ./src/memory/paging/paging.h
	mkdir -p ./build
	$(GCC) $(GCC_INCLUDES) $(GCC_COMMON_FLAGS) -c ./src/kernel.c -o ./build/kernel.o
./build/gdt/gdt.o: ./src/gdt/gdt.rs
	mkdir -p ./build/gdt
	$(RUSTC) $(RUST_COMMON_FLAGS) -C debug-assertions=off -C opt-level=0 \
		-o ./build/gdt/gdt.o ./src/gdt/gdt.rs
./build/gdt/gdt.asm.o: ./src/gdt/gdt.asm
	mkdir -p ./build/gdt
	nasm -f elf -g ./src/gdt/gdt.asm -o ./build/gdt/gdt.asm.o
./build/tasks/tss.o: ./src/tasks/tss.rs
	mkdir -p ./build/tasks
	$(RUSTC) $(RUST_COMMON_FLAGS) -C debug-assertions=off -C opt-level=0 \
		-o ./build/tasks/tss.o ./src/tasks/tss.rs
./build/tasks/task.o: ./src/tasks/task.c ./src/tasks/task.h ./src/tasks/process.h ./src/config.h ./src/memory/paging/paging.h ./src/memory/heap/kheap.h ./src/memory/memory.h ./src/status.h
	mkdir -p ./build/tasks
	$(GCC) $(GCC_INCLUDES) $(GCC_COMMON_FLAGS) -c ./src/tasks/task.c -o ./build/tasks/task.o
./build/tasks/process.o: ./src/tasks/process.c ./src/tasks/process.h ./src/tasks/task.h ./src/config.h ./src/fs/file.h ./src/memory/paging/paging.h ./src/memory/heap/kheap.h ./src/memory/memory.h ./src/string/string.h ./src/status.h
	mkdir -p ./build/tasks
	$(GCC) $(GCC_INCLUDES) $(GCC_COMMON_FLAGS) -c ./src/tasks/process.c -o ./build/tasks/process.o
./build/tasks/task.asm.o: ./src/tasks/task.asm
	mkdir -p ./build/tasks
	nasm -f elf -g ./src/tasks/task.asm -o ./build/tasks/task.asm.o
./testfiles/blank.bin: ./programs/blank.asm
	mkdir -p ./testfiles
	nasm -f bin ./programs/blank.asm -o ./testfiles/blank.bin
./build/tests/test.o: ./src/tests/test.c ./src/tests/test.h
	mkdir -p ./build/tests
	$(GCC) $(GCC_INCLUDES) $(GCC_COMMON_FLAGS) -c ./src/tests/test.c -o ./build/tests/test.o
./build/tests/test_%.o: ./src/tests/test_%.c ./src/tests/test.h
	mkdir -p ./build/tests
	$(GCC) $(GCC_INCLUDES) $(GCC_COMMON_FLAGS) -c $< -o $@
./build/fs/pathparser.o: ./src/fs/pathparser.c ./src/fs/pathparser.h ./src/abi/types.h
	mkdir -p ./build/fs
	$(GCC) $(GCC_INCLUDES) $(GCC_COMMON_FLAGS) -c ./src/fs/pathparser.c -o ./build/fs/pathparser.o
./build/fs/file.o: ./src/fs/file.c ./src/fs/file.h ./src/abi/types.h
	mkdir -p ./build/fs
	$(GCC) $(GCC_INCLUDES) $(GCC_COMMON_FLAGS) -c ./src/fs/file.c -o ./build/fs/file.o
./build/fs/fat/fat16.o: ./src/fs/fat/fat16/mod.rs ./src/fs/fat/fat16/path.rs ./src/fs/fat/fat16/types.rs $(ABI_RLIB)
	mkdir -p ./build/fs/fat
	$(RUSTC) $(RUST_COMMON_FLAGS) $(ABI_EXTERN) -C debug-assertions=off -C opt-level=0 \
		-o ./build/fs/fat/fat16.o ./src/fs/fat/fat16/mod.rs
./build/terminal/console.o: ./src/terminal/console.c ./src/terminal/console.h ./src/terminal/framebuffer_terminal.h ./src/string/string.h
	mkdir -p ./build/terminal
	$(GCC) $(GCC_INCLUDES) $(GCC_COMMON_FLAGS) -c ./src/terminal/console.c -o ./build/terminal/console.o
./build/terminal/framebuffer_terminal.o: ./src/terminal/framebuffer_terminal.rs ./src/terminal/framebuffer_terminal.h ./src/terminal/default8x16.rs
	mkdir -p ./build/terminal
	$(RUSTC) $(RUST_COMMON_FLAGS) -C debug-assertions=off -C opt-level=0 -o ./build/terminal/framebuffer_terminal.o ./src/terminal/framebuffer_terminal.rs
./build/string/string.o: ./src/string/string.rs $(ABI_RLIB)
	mkdir -p ./build/string
	$(RUSTC) $(RUST_COMMON_FLAGS) $(ABI_EXTERN) -C opt-level=0 \
		-o ./build/string/string.o ./src/string/string.rs
./build/idt/idt.asm.o: ./src/idt/idt.asm
	mkdir -p ./bin ./build/idt
	nasm -f elf -g ./src/idt/idt.asm -o ./build/idt/idt.asm.o
./build/tss/tss.asm.o: ./src/tasks/tss.asm
	mkdir -p ./bin ./build/tss
	nasm -f elf -g ./src/tasks/tss.asm -o ./build/tss/tss.asm.o
./build/idt/idt.o: ./src/idt/idt.c ./src/idt/idt.h ./src/config.h ./src/terminal/console.h ./src/memory/memory.h
	mkdir -p ./build/idt
	$(GCC) $(GCC_INCLUDES) -I./src/idt $(GCC_COMMON_FLAGS) -c ./src/idt/idt.c -o ./build/idt/idt.o
./build/memory/memory.o: ./src/memory/memory.c ./src/memory/memory.h
	mkdir -p ./build/memory
	$(GCC) $(GCC_INCLUDES) -I./src/memory $(GCC_COMMON_FLAGS) -c ./src/memory/memory.c -o ./build/memory/memory.o
./build/io/io.asm.o: ./src/io/io.asm
	mkdir -p ./bin ./build/io
	nasm -f elf -g ./src/io/io.asm -o ./build/io/io.asm.o
./build/memory/heap/heap.o: ./src/memory/heap/heap.c ./src/memory/heap/heap.h
	mkdir -p ./build/memory/heap
	$(GCC) $(GCC_INCLUDES) -I./src/memory/heap $(GCC_COMMON_FLAGS) -c ./src/memory/heap/heap.c -o ./build/memory/heap/heap.o
./build/memory/heap/kheap.o: ./src/memory/heap/kheap.c ./src/memory/heap/kheap.h ./src/config.h ./src/terminal/console.h
	mkdir -p ./build/memory/heap
	$(GCC) $(GCC_INCLUDES) -I./src/memory/heap $(GCC_COMMON_FLAGS) -c ./src/memory/heap/kheap.c -o ./build/memory/heap/kheap.o
./build/memory/paging/paging.o: ./src/memory/paging/paging.c ./src/memory/paging/paging.h ./src/memory/heap/kheap.h
	mkdir -p ./build/memory/paging
	$(GCC) $(GCC_INCLUDES) -I./src/memory/paging $(GCC_COMMON_FLAGS) -std=gnu99 -c ./src/memory/paging/paging.c -o ./build/memory/paging/paging.o
./build/memory/paging/paging.asm.o: ./src/memory/paging/paging.asm
	mkdir -p ./build/memory/paging
	nasm -f elf -g ./src/memory/paging/paging.asm -o ./build/memory/paging/paging.asm.o
./build/disk/disk.o: ./src/disk/disk.c ./src/disk/disk.h ./src/config.h ./src/abi/types.h
	mkdir -p ./build/disk
	$(GCC) $(GCC_INCLUDES) -I./src/disk $(GCC_COMMON_FLAGS) -std=gnu99 -c ./src/disk/disk.c -o ./build/disk/disk.o
./build/disk/streamer.o: ./src/disk/streamer.rs ./src/disk/streamer.h $(ABI_RLIB)
	mkdir -p ./build/disk
	$(RUSTC) $(RUST_COMMON_FLAGS) $(ABI_EXTERN) -C debug-assertions=off -C opt-level=0 \
		-o ./build/disk/streamer.o ./src/disk/streamer.rs

clean:
	rm -f ./bin/boot.bin ./bin/kernel.bin ./bin/os.bin ./testfiles/blank.bin \
		./build/kernel.asm.o ./build/kernel.o ./build/terminal/console.o ./build/terminal/framebuffer_terminal.o ./build/string/string.o ./build/kernelfull.o \
		./build/gdt/gdt.o ./build/gdt/gdt.asm.o \
		./build/tasks/tss.o ./build/tasks/task.o ./build/tasks/task.asm.o ./build/tasks/process.o ./build/tss/tss.asm.o \
		./build/idt/idt.asm.o ./build/idt/idt.o ./build/io/io.asm.o \
		./build/fs/pathparser.o ./build/fs/file.o ./build/fs/fat/fat16.o \
		$(ABI_RLIB) \
		./build/kernel-symbols.elf ./build/linker-debug.ld \
		./build/memory/memory.o \
		./build/memory/heap/heap.o ./build/memory/heap/kheap.o \
		./build/memory/paging/paging.o ./build/memory/paging/paging.asm.o \
		./build/disk/disk.o ./build/disk/streamer.o

format:
	clang-format -i $(C_FORMAT_FILES)
	rustfmt --edition 2024 $(RUST_FORMAT_FILES)

build: ./bin/boot.bin ./bin/kernel.bin ./testfiles/blank.bin
	mkdir -p ./bin ./build/memory ./build/idt
	rm -f ./bin/os.bin
	dd if=./bin/boot.bin >> ./bin/os.bin
	dd if=./bin/kernel.bin >> ./bin/os.bin

	image_bytes=$$(wc -c < ./bin/os.bin); \
		truncate -s $$((($$image_bytes + 511) / 512 * 512)) ./bin/os.bin
	dd if=/dev/zero bs=1M count=16 >> ./bin/os.bin

ifeq ($(SKIP_TESTFILES),0)
	sudo mkdir -p /mnt/d
	sudo mount -t vfat ./bin/os.bin /mnt/d
	sudo cp ./testfiles/hello.txt /mnt/d
	sudo cp ./testfiles/blank.bin /mnt/d
	sudo umount /mnt/d
endif

run: build
	$(QEMU) -drive file=./bin/os.bin,format=raw

# Build if needed, then start QEMU paused with -S and attach GDB.
run-debug: build ./build/kernel-symbols.elf
	@$(QEMU) -drive file=./bin/os.bin,format=raw -S -gdb tcp::1234 -monitor none & \
	qemu_pid=$$!; \
	trap 'kill $$qemu_pid 2>/dev/null || true; wait $$qemu_pid 2>/dev/null || true' EXIT INT TERM; \
	$(GDB) -q ./build/kernel-symbols.elf -ex 'target remote localhost:1234'