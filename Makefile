RUSTC ?= rustc
RUST_TARGET ?= i686-unknown-linux-gnu
FILES = ./build/kernel.asm.o ./build/kernel.o ./build/config.o ./build/status.o ./build/string/string.o ./build/terminal/terminal.o ./build/tests/test.o $(patsubst src/tests/test_%.c,build/tests/test_%.o,$(wildcard src/tests/test_*.c)) ./build/fs/file.o ./build/fs/pathparser.o ./build/idt/idt.asm.o ./build/idt/idt.o ./build/memory/memory.o ./build/io/io.asm.o ./build/memory/heap/heap.o ./build/memory/heap/kheap.o ./build/memory/paging/paging.o ./build/memory/paging/paging.asm.o ./build/disk/disk.o ./build/disk/streamer.o
INCLUDES = -I./src
FLAGS = -g -ffreestanding -falign-jumps -falign-functions -falign-labels -falign-loops -fstrength-reduce -fomit-frame-pointer -finline-functions -Wno-unused-function -fno-builtin -Werror -Wno-unused-label -Wno-cpp -Wno-unused-parameter -nostdlib -nostartfiles -nodefaultlibs -Wall -O0 -Iinc
.PHONY: build clean run

./bin/kernel.bin: $(FILES)
	mkdir -p ./bin ./build
	i686-elf-ld -g -relocatable $(FILES) -o ./build/kernelfull.o
	i686-elf-gcc $(FLAGS) -T ./src/linker.ld -o ./bin/kernel.bin -ffreestanding -O0 -nostdlib ./build/kernelfull.o
./bin/boot.bin: ./src/boot/boot.asm ./bin/kernel.bin
	mkdir -p ./bin ./build
	sectors=$$((($$(wc -c < ./bin/kernel.bin) + 511) / 512)); \
		nasm -f bin -D KERNEL_SECTORS=$$sectors ./src/boot/boot.asm -o ./bin/boot.bin
./build/kernel.asm.o: ./src/kernel.asm
	mkdir -p ./bin ./build
	nasm -f elf -g ./src/kernel.asm -o ./build/kernel.asm.o
./build/kernel.o: ./src/kernel.c ./src/kernel.h ./src/terminal/terminal.h ./src/memory/paging/paging.h
	mkdir -p ./build
	i686-elf-gcc $(INCLUDES) $(FLAGS) -c ./src/kernel.c -o ./build/kernel.o
./build/tests/test.o: ./src/tests/test.c ./src/tests/test.h
	mkdir -p ./build/tests
	i686-elf-gcc $(INCLUDES) $(FLAGS) -c ./src/tests/test.c -o ./build/tests/test.o
./build/tests/test_%.o: ./src/tests/test_%.c ./src/tests/test.h
	mkdir -p ./build/tests
	i686-elf-gcc $(INCLUDES) $(FLAGS) -c $< -o $@
./build/fs/pathparser.o: ./src/fs/pathparser.c ./src/fs/pathparser.h
	mkdir -p ./build/fs
	i686-elf-gcc $(INCLUDES) $(FLAGS) -c ./src/fs/pathparser.c -o ./build/fs/pathparser.o
./build/fs/file.o: ./src/fs/file.c ./src/fs/file.h
	mkdir -p ./build/fs
	i686-elf-gcc $(INCLUDES) $(FLAGS) -c ./src/fs/file.c -o ./build/fs/file.o  
./build/config.o: ./src/config.c ./src/config.h
	mkdir -p ./build
	i686-elf-gcc $(INCLUDES) $(FLAGS) -c ./src/config.c -o ./build/config.o
./build/status.o: ./src/status.c ./src/status.h
	mkdir -p ./build
	i686-elf-gcc $(INCLUDES) $(FLAGS) -c ./src/status.c -o ./build/status.o
./build/terminal/terminal.o: ./src/terminal/terminal.c ./src/terminal/terminal.h ./src/string/string.h
	mkdir -p ./build/terminal
	i686-elf-gcc $(INCLUDES) $(FLAGS) -c ./src/terminal/terminal.c -o ./build/terminal/terminal.o
./build/string/string.o: ./src/string/string.rs
	mkdir -p ./build/string
	$(RUSTC) --edition=2024 --crate-type lib --emit=obj --target $(RUST_TARGET) \
		-C panic=abort -C overflow-checks=off -C opt-level=0 \
		-C relocation-model=static -C no-redzone=yes \
		-o ./build/string/string.o ./src/string/string.rs
./build/idt/idt.asm.o: ./src/idt/idt.asm
	mkdir -p ./bin ./build/idt
	nasm -f elf -g ./src/idt/idt.asm -o ./build/idt/idt.asm.o
./build/idt/idt.o: ./src/idt/idt.c ./src/idt/idt.h ./src/config.h ./src/terminal/terminal.h ./src/memory/memory.h
	mkdir -p ./build/idt
	i686-elf-gcc $(INCLUDES) -I./src/idt $(FLAGS) -c ./src/idt/idt.c -o ./build/idt/idt.o
./build/memory/memory.o: ./src/memory/memory.c ./src/memory/memory.h
	mkdir -p ./build/memory
	i686-elf-gcc $(INCLUDES) -I./src/memory $(FLAGS) -c ./src/memory/memory.c -o ./build/memory/memory.o
./build/io/io.asm.o: ./src/io/io.asm
	mkdir -p ./bin ./build/io
	nasm -f elf -g ./src/io/io.asm -o ./build/io/io.asm.o
./build/memory/heap/heap.o: ./src/memory/heap/heap.c ./src/memory/heap/heap.h
	mkdir -p ./build/memory/heap
	i686-elf-gcc $(INCLUDES) -I./src/memory/heap $(FLAGS) -c ./src/memory/heap/heap.c -o ./build/memory/heap/heap.o
./build/memory/heap/kheap.o: ./src/memory/heap/kheap.c ./src/memory/heap/kheap.h ./src/config.h ./src/terminal/terminal.h
	mkdir -p ./build/memory/heap
	i686-elf-gcc $(INCLUDES) -I./src/memory/heap $(FLAGS) -c ./src/memory/heap/kheap.c -o ./build/memory/heap/kheap.o
./build/memory/paging/paging.o: ./src/memory/paging/paging.c ./src/memory/paging/paging.h ./src/memory/heap/kheap.h
	mkdir -p ./build/memory/paging
	i686-elf-gcc $(INCLUDES) -I./src/memory/paging $(FLAGS) -std=gnu99 -c ./src/memory/paging/paging.c -o ./build/memory/paging/paging.o
./build/memory/paging/paging.asm.o: ./src/memory/paging/paging.asm
	mkdir -p ./build/memory/paging
	nasm -f elf -g ./src/memory/paging/paging.asm -o ./build/memory/paging/paging.asm.o
./build/disk/disk.o: ./src/disk/disk.c ./src/disk/disk.h ./src/config.h
	mkdir -p ./build/disk
	i686-elf-gcc $(INCLUDES) -I./src/disk $(FLAGS) -std=gnu99 -c ./src/disk/disk.c -o ./build/disk/disk.o
./build/disk/streamer.o: ./src/disk/streamer.rs ./src/disk/streamer.h ./src/config.h ./src/status.h
	mkdir -p ./build/disk
	$(RUSTC) --edition=2024 --crate-type lib --emit=obj --target $(RUST_TARGET) \
		-C panic=abort -C overflow-checks=off -C debug-assertions=off -C opt-level=0 \
		-C relocation-model=static -C no-redzone=yes \
		-o ./build/disk/streamer.o ./src/disk/streamer.rs

clean:
	rm -f ./bin/boot.bin ./bin/kernel.bin ./bin/os.bin \
		./build/kernel.asm.o ./build/kernel.o ./build/config.o ./build/status.o ./build/terminal/terminal.o ./build/string/string.o ./build/kernelfull.o \
		./build/idt/idt.asm.o ./build/idt/idt.o ./build/io/io.asm.o \
		./build/memory/memory.o \
		./build/memory/heap/heap.o ./build/memory/heap/kheap.o \
		./build/memory/paging/paging.o ./build/memory/paging/paging.asm.o \
		./build/disk/disk.o ./build/disk/streamer.o

build: ./bin/boot.bin ./bin/kernel.bin
	mkdir -p ./bin ./build/memory ./build/idt
	rm -f ./bin/os.bin
	dd if=./bin/boot.bin >> ./bin/os.bin
	dd if=./bin/kernel.bin >> ./bin/os.bin
	image_bytes=$$(wc -c < ./bin/os.bin); \
		truncate -s $$((($$image_bytes + 511) / 512 * 512)) ./bin/os.bin

run: build
	qemu-system-x86_64 -drive file=./bin/os.bin,format=raw
