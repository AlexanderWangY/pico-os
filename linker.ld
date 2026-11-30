MEMORY
{
	/* ROM is fixed at manufacture time, do not use it for anything */
	/* ROM (rx) : ORIGIN = 0x00000000, LENGTH = 32K */
	FLASH (rx) : ORIGIN = 0x10000000, LENGTH = 4M
	RAM (wrx) : ORIGIN = 0x20000000, LENGTH = 520K
}

ENTRY(_start)

SECTIONS
{
	/* For the _start since we need it after image_def reads */
	/* TODO: instead figure out a way to set the entry_point and stack pointer in a new item */
	.text.boot :
	{
		*(.text.boot)
		. = ALIGN(4);
	} > FLASH

	.image_def :
	{
		KEEP(*(.image_def))
		. = ALIGN(4);
	} > FLASH

	.text :
	{
		*(.text)
		*(.text*)
		. = ALIGN(4);
		_etext = .;
	} > FLASH

	.rodata :
	{
		*(.rodata)
		*(.rodata*)
		*(.srodata)
		*(.srodata*)
		. = ALIGN(4);
	} > FLASH

	/* used by startup to init data */
	_sidata = LOADADDR(.data);

	.data :
	{
		_sdata = .;
		*(.data)
		*(.data*)
		*(.sdata)
		*(.sdata*)
		. = ALIGN(4);
		_edata = .;
	} > RAM AT > FLASH

	. = ALIGN(4);

	.bss :
	{
		_sbss = .;
		*(.bss)
		*(.bss*)
		*(.sbss)
		*(.sbss*)
		*(COMMON)
		. = ALIGN(4);
		_ebss = .;
	} > RAM
}
