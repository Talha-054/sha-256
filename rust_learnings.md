# Rust Learnings from SHA-256 Implementation

---

## 1. `String::new()`

Creates a new empty `String` on the heap.

```rust
let mut input = String::new();
```

`String` is growable and heap-allocated. Different from `&str` which is a fixed string slice.

---

## 2. `Vec::new()` and `Vec<T>`

Creates a new empty vector — a growable array on the heap.

```rust
let mut input_32_bits: Vec<u32> = Vec::new();
let mut h_8 = Vec::new(); // Rust infers the type
```

- `Vec<u32>` — vector of 32-bit unsigned integers
- `Vec<u8>` — vector of 8-bit unsigned integers
- Elements can be added with `.push()`

---

## 3. `io::stdin().read_line(&mut input).unwrap()`

Reads a line from standard input (terminal) into a `String`.

```rust
io::stdin().read_line(&mut input).unwrap();
```

- `&mut input` — passes a mutable reference so the function can write into it
- `.unwrap()` — extracts the value from a `Result`, panics if there's an error

---

## 4. `.trim()`

Removes whitespace (including `\n` newline) from both ends of a string.

```rust
let input = input.trim();
```

When you press Enter after typing, a `\n` gets added. `.trim()` removes it.

---

## 5. `.bytes().collect()`

Converts a string into a `Vec<u8>` — each character becomes its ASCII byte value.

```rust
let mut input_bytes: Vec<u8> = input.bytes().collect();
```

- `.bytes()` returns an iterator of `u8` values
- `.collect()` gathers the iterator into a collection (here a `Vec<u8>`)

---

## 6. `.push()`

Appends a single element to the end of a `Vec`.

```rust
input_bytes.push(128);
input_bytes.push(0);
```

Grows the vector by one element each call.

---

## 7. `.len()`

Returns the number of elements in a `Vec` or `String`.

```rust
if input_bytes.len() % 64 == 56 {
```

Returns a `usize` type.

---

## 8. `as` — Type Casting

Converts a value from one type to another.

```rust
input.len() as u64   // usize → u64
x as f64             // u16 → f64
h_value as u32       // f64 → u32
result_bits[i] as u32 // u8 → u32
```

Common casts used:

- `as f64` — to do floating point math
- `as u32` — to convert back to integer
- `as u8` — to fit into a byte

---

## 9. `.to_be_bytes()`

Converts a number into an array of bytes in **big-endian** order (most significant byte first).

I honestly struggled to make a mental model on what exactly is big-endian means.
So assume u have a number in base 10 - 1234.
we can also write it as 1x1000 + 2x100 + 3x10 + 4x1.
so among this which number is the biggest (obviously left most ie 1).
so big-endians means BIG END FIRST.
this number is already in big-endain so is noramlly bits that we write 1011010.
left most bit is 1 with highest 2\*power.

opposite of this concept would be Little-endian.
which means LITTLE END FIRST.
so a number 1234 if in big-endian will be stored in RAM in order 1-2-3-4.
incase of little endian order will be 4-3-2-1.

1234 - big-endian
4321 - little-endian when u read from RAM u revrse it first

BOTH DECIDES HOW DATA WILL ACTUALLY BE STORED IN RAM IN WHAT ORDER
default behaviour is Little-endian for most machines.
SHA-256 forces to use big-endian

```rust
let bit_len = (input.len() as u64 * 8).to_be_bytes();
```

so unlike in js where .length return NO OF LETTERS (inclusing whitespaces) in string or incase of array NO OF ELEMENTs.
.len in rust gives you TOTAL BYTE COUNT in case of strings and behaves exactly same as js in case of Vec.
i hope now u realize why I'm mulitplying it with 8 (to get total bits count).
then storing in u64 so remaining bits gets automatically padded with 0.

Now since i have length of input stored in 64 bits.
to_be_bytes fn converts this u64 into array of sep bytes (array with 8 elements) each array item as u8.
now since i have Arr[u8] i can easily padd it with result i got after message schedule which is also in Arr[u8].

`u64` → `[u8; 8]` — an array of 8 bytes. SHA-256 requires big-endian byte order.

---

## 10. `.extend_from_slice()`

Appends all elements from a slice to a `Vec`.

```rust
input_bytes.extend_from_slice(&bit_len);
```

Instead of pushing one element at a time, this copies an entire array/slice at once.

---

## 11. `.chunks(n)`

Splits a slice into chunks of `n` elements each, returns an iterator.

```rust
for chunk in input_bytes.chunks(4) {
```

Each `chunk` is a `&[u8]` slice of 4 bytes. Used to group 4 bytes into one `u32`.

---

## 12. `u32::from_be_bytes()`

Converts an array of 4 bytes into a single `u32`, interpreting them as big-endian.

```rust
u32::from_be_bytes(chunk.try_into().unwrap())
```

Reverse of `.to_be_bytes()`. Takes `[u8; 4]` and produces a `u32`.

---

## 13. `.try_into().unwrap()`

Attempts a conversion that might fail, then unwraps the result.

```rust
chunk.try_into().unwrap()
```

Here it converts `&[u8]` (a slice of unknown length) into `[u8; 4]` (fixed size array). It can fail if the slice isn't exactly 4 elements, so `.unwrap()` panics if that happens.

---

## 14. `.wrapping_add()`

Adds two numbers and wraps around on overflow instead of panicking.

```rust
position_16.wrapping_add(scramble_a(position_15))
```

In SHA-256 all additions are mod 2³². Without `wrapping_add`, Rust panics in debug mode when a `u32` overflows. With it, it just wraps around silently — which is exactly what SHA-256 requires.

---

## 15. `.rotate_right(n)`

Rotates the bits of a number right by `n` positions. Bits that fall off the right end come back on the left.

```rust
x.rotate_right(7)
```

Different from `>>` (right shift) — shift drops bits permanently, rotate brings them back around.

Example with 8 bits:

```
rotate_right(1): 10110001 → 11011000
shift_right(1):  10110001 → 01011000  (leftmost bit becomes 0)
```

---

## 16. `>>` — Right Shift

Shifts all bits right by n positions. Bits that fall off are lost. Left side fills with 0s.

```rust
x >> 3
```

so x can be any no, suppose its 7 so in base2 it will be 0111.
so in rust when we write x >> 3. rest assured it works with bits.
original: 0111
after right shift3: 0000
see 7 is gone in the air, this is call **information loss** or **data destruction**.
now try to reverse this shift left by 3, you will never get back to 7.

Each right shift divides by 2. Used in σ0 and σ1 functions of SHA-256.

---

## 17. `<<` — Left Shift

Shifts all bits left by n positions. Right side fills with 0s.

```rust
(result_bits[i] as u32) << i
```

Each left shift multiplies by 2. `1 << i` = 2^i. Used to reconstruct a `u32` from individual bits.

---

## 18. `^` — XOR (Bitwise Exclusive OR)

Compares bits — returns 1 where bits are different, 0 where they are the same.

```rust
x.rotate_right(7) ^ x.rotate_right(18) ^ (x >> 3)
```

```
0 ^ 0 = 0
0 ^ 1 = 1
1 ^ 0 = 1
1 ^ 1 = 0  ← both 1 = 0 (this is what makes it "exclusive")
```

---

## 19. `&` — AND (Bitwise)

Both bits must be 1 to get 1. Acts as a mask.

```rust
((e >> i) & 1) as u8
```

`& 1` isolates the rightmost bit — zeros out everything else, lets only position 0 through.

```
0 & 0 = 0
0 & 1 = 0
1 & 0 = 0
1 & 1 = 1
```

ok so this one very very hard to digest. still let me try
so whole idea of above operation is to get right most bit.
imagine a number 7 in base2 it will be 0111.
now u want to store those bits in array [0,1,1,1].
type u8 so 7 will be stored as 00000111 - 8 bits.
now in loop we will perform 8 rounds each round will give us right most bit.
first_round: 00000111 & 0000001 = 00000001 (equals to 1 in base10) (index 0 so no right shift) **1**
second_round: 00000011 & 00000001 = 00000001 (right shidt by 1) **1**
third round: 00000001 & 00000001 = 00000001 (right shift by 2) **1**
fourth_round: 00000000 & 00000001 = 00000000 (equals to 0 in base 10) (right shift by 3) **0**
eventually you will end up with [1,1,1,0,0,0,0,0].

---

## 20. Fixed Size Arrays `[T; N]`

Stack-allocated array of fixed size. Must be initialized.

```rust
let mut e_bits = [0u8; 32];
```

- `0u8` — fill with zeros of type `u8`
- `32` — exactly 32 elements
- Faster than `Vec` — lives on the stack, no heap allocation

---

## 21. `.iter().enumerate()`

Iterates over a collection giving both the index and the value.

```rust
for (index, bit) in e_bits.iter().enumerate() {
```

- `.iter()` — creates an iterator that gives references (`&u8`)
- `.enumerate()` — wraps each element with its index `(0, &val), (1, &val)...`

---

## 22. Dereferencing with `*`

`.iter()` gives references (`&u8`). To compare the actual value, dereference with `*`.

```rust
if *bit == 0 {
```

Without `*` you're comparing `&u8` with an integer — Rust won't allow it.

---

## 23. `f64` Methods

```rust
(x as f64).sqrt()   // square root
(x as f64).cbrt()   // cube root
h_value.fract()     // fractional part only (drops integer part)
h_value.trunc()     // integer part only (drops fractional part)
2.0_f64.powi(32)    // 2.0 raised to power 32 (integer exponent)
```

- `_f64` suffix — explicitly tells Rust this is an `f64` literal
- `powi` — power with integer exponent (the `i` means integer)

---

## 24. `const`

A compile-time constant. Never changes, available everywhere in the file.

```rust
const PRIME_NUMBERS: [u16; 64] = [...];
```

- Must have a type annotation
- ALL_CAPS naming convention in Rust
- Lives for the entire program

---

## 25. `print!` vs `println!`

```rust
print!("{:08x}", val)   // no newline at end
println!()              // just a newline
```

- `print!` — prints without moving to next line
- `println!` — prints and adds newline
- `{:08x}` — format as hex, minimum 8 characters, pad with leading zeros

---

## 26. `let` vs `let mut`

```rust
let input = input.trim();      // immutable — cannot be changed
let mut a: u32 = h_8[0];      // mutable — can be reassigned
```

Rust defaults to immutable. You must explicitly opt into mutability with `mut`. This prevents accidental changes.

---

## 27. Type Inference

Rust can figure out the type from context — you don't always need to write it.

```rust
let mut h_8 = Vec::new();         // Rust infers Vec<u32> from usage
let mut b = h_8[1];               // Rust infers u32
```

But sometimes you must be explicit:

```rust
let mut input_32_bits: Vec<u32> = Vec::new();  // needed here so Rust knows the type early
```

---

## 28. `use std::io`

Brings the `io` module from the standard library into scope.

```rust
use std::io;
```

Without this you'd have to write `std::io::stdin()` every time. With it, just `io::stdin()`.
