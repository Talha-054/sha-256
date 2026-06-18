use std::io;

const PRIME_NUMBERS: [u16; 64] = [
    2, 3, 5, 7, 11, 13, 17, 19, 23, 29, 31, 37, 41, 43, 47, 53, 59, 61, 67, 71, 73, 79, 83, 89, 97,
    101, 103, 107, 109, 113, 127, 131, 137, 139, 149, 151, 157, 163, 167, 173, 179, 181, 191, 193,
    197, 199, 211, 223, 227, 229, 233, 239, 241, 251, 257, 263, 269, 271, 277, 281, 283, 293, 307,
    311,
];

fn main() {
    let mut input = String::new();
    let mut input_32_bits: Vec<u32> = Vec::new();

    io::stdin().read_line(&mut input).unwrap();
    let input = input.trim();
    // #########################################################
    // STEP-1 PRE-PROCESSING | Padding
    // #########################################################
    // converting user input to bytes so we can start the padding
    // test case: 'Talha' so byte length will be 5
    // padding adding 128 ASCII equiva of 1 in the end
    let mut input_bytes: Vec<u8> = input.bytes().collect();
    input_bytes.push(128);
    // now keep adding zero in the end till we get 8 bytes less then 64 multiple or 64 bits less than 512 bits multiple (sticking to bytes)
    loop {
        if input_bytes.len() % 64 == 56 {
            break;
        };
        input_bytes.push(0);
    }
    // now we have to store length of original string in 64 bit (big-endian)
    let bit_len = (input.len() as u64 * 8).to_be_bytes();
    // adding that bit length of original string as 64 bit and appending to end (this is y we left 8 bytes or 64 bits when we were padding with 0)
    input_bytes.extend_from_slice(&bit_len);
    // chunking 64 (8 bit each) bytes into 4 bytes each (32 bit each) -> TOTAL BITS WILL REMIAN SAME 512 bits
    for chunk in input_bytes.chunks(4) {
        input_32_bits.push(u32::from_be_bytes(chunk.try_into().unwrap()));
    }
    // #########################################
    // STEP-2 MESSAGE SCHEDULE
    // #########################################
    // now we are down to 16 u32 instead of 64 u8
    // we will compute 48 u32 more so we wil have again have 64 u32 this time. so total bits increased from 512 bits to 2048 bits
    // so bytes at 16, 15, 7, 2 positions will be taken to compute 17th byte till we have total 64 bytes | 512 bits to 2048 bits
    // take 16th one as it is + apply σ0 (scramble_a) to 15th one + 7th as it is + apply σ1 (scramble_b) to 2th position byte
    // σ0 = scramble_a | flipping bits
    // σ1 = scramble_b | flipping bits
    // my brain stopped braining till this point
    for i in 16..64 {
        let position_16 = input_32_bits[i - 16];
        let position_15 = input_32_bits[i - 15];
        let position_7 = input_32_bits[i - 7];
        let position_2 = input_32_bits[i - 2];
        let res: u32 = position_16
            .wrapping_add(scramble_a(position_15))
            .wrapping_add(position_7)
            .wrapping_add(scramble_b(position_2));
        input_32_bits.push(res);
    }
    // ###########################################
    // STEP-3a INITIALIZING WORKING VARIABLES
    // ###########################################
    let mut h_8 = Vec::new();
    let mut k_constants = Vec::new();

    for i in 0..8 {
        h_8.push(prime_scramble(PRIME_NUMBERS[i]));
    }

    for i in 0..64 {
        k_constants.push(prime_scramble_3(PRIME_NUMBERS[i]));
    }
    let mut a: u32 = h_8[0];
    let mut b = h_8[1];
    let mut c = h_8[2];
    let mut d = h_8[3];
    let mut e = h_8[4];
    let mut f = h_8[5];
    let mut g = h_8[6];
    let mut h = h_8[7];

    // #############################################
    // STEP-3b COMPRESSION
    // #############################################
    // so in compression there will be total of 64 rounds or iteration.
    // in each round two new u32 T1 and T2 will be computed
    // T1 = h + big_sigma_1(e) + ch(e,f,g) _ k_contants[i] + input_32_bits[i]
    // T2 = big_sigma_0(a) + maj(a,b,c)
    // then apart from a and e rest working variables will be replaced with their preceding working var
    // a = T1 + T2
    // e = d(before shifting) + T1
    // b = a (before shifing)

    for i in 0..64 {
        let t_1 = h
            .wrapping_add(big_sigma_1(e))
            .wrapping_add(ch(e, f, g))
            .wrapping_add(k_constants[i])
            .wrapping_add(input_32_bits[i]);
        let t_2 = big_sigma_0(a).wrapping_add(maj(a, b, c));

        h = g;
        g = f;
        f = e;
        e = d.wrapping_add(t_1);
        d = c;
        c = b;
        b = a;
        a = t_1.wrapping_add(t_2);
    }
    // #############################################
    // Step-3c COMPUTE INTERMEDIATE HASH VALUE
    // #############################################
    h_8[0] = h_8[0].wrapping_add(a);
    h_8[1] = h_8[1].wrapping_add(b);
    h_8[2] = h_8[2].wrapping_add(c);
    h_8[3] = h_8[3].wrapping_add(d);
    h_8[4] = h_8[4].wrapping_add(e);
    h_8[5] = h_8[5].wrapping_add(f);
    h_8[6] = h_8[6].wrapping_add(g);
    h_8[7] = h_8[7].wrapping_add(h);

    for val in &h_8 {
        print!("{:08x}", val)
    }
    println!();
}

// to calulate H values first 8 prime number
// find ###square### root of prime
// only take fraction part
// from fraction part take only first 32 bits and return
fn prime_scramble(x: u16) -> u32 {
    let mut h_value: f64 = (x as f64).sqrt();
    h_value = h_value.fract() * 2.0_f64.powi(32);
    h_value = h_value.trunc();
    return h_value as u32;
}
// to calulate K constants first 64 prime number
// find ###cube### root of prime
// only take fraction part
// from fraction part take only first 32 bits and return
fn prime_scramble_3(x: u16) -> u32 {
    let mut k_constant: f64 = (x as f64).cbrt();
    k_constant = k_constant.fract() * 2.0_f64.powi(32);
    k_constant = k_constant.trunc();
    return k_constant as u32;
}

fn scramble_a(x: u32) -> u32 {
    x.rotate_right(7) ^ x.rotate_right(18) ^ (x >> 3)
}

fn scramble_b(x: u32) -> u32 {
    x.rotate_right(17) ^ x.rotate_right(19) ^ (x >> 10)
}

fn big_sigma_0(x: u32) -> u32 {
    x.rotate_right(2) ^ x.rotate_right(13) ^ x.rotate_right(22)
}

fn big_sigma_1(x: u32) -> u32 {
    x.rotate_right(6) ^ x.rotate_right(11) ^ x.rotate_right(25)
}
// for 3 32 bits numbers u32 suppose e f g
// if 0th index of e is 1 then take whatever is at 0th index of f
// if 0th index of e is 0 then take whatever is at 0th index of g
fn ch(e: u32, f: u32, g: u32) -> u32 {
    let mut e_bits = [0u8; 32];
    let mut f_bits = [0u8; 32];
    let mut g_bits = [0u8; 32];
    let mut result_bits = [0u8; 32];
    let mut result: u32 = 0;
    // converting each u32 numbers into array of bits
    for i in 0..32 {
        e_bits[i] = ((e >> i) & 1) as u8;
        f_bits[i] = ((f >> i) & 1) as u8;
        g_bits[i] = ((g >> i) & 1) as u8;
    }

    for (index, bit) in e_bits.iter().enumerate() {
        if *bit == 0 {
            result_bits[index] = g_bits[index]
        } else {
            result_bits[index] = f_bits[index]
        }
    }
    for i in 0..32 {
        result += (result_bits[i] as u32) << i;
    }
    return result;
}
// given three 32 bits numbers suppose a b c
// take 0 or 1 whosoever appeared more at 0th index of all 3 numbers (in bits) will become result[0] = 0 or 1 more occuring bit at index 0 of a b c
fn maj(a: u32, b: u32, c: u32) -> u32 {
    let mut a_bits = [0u8; 32];
    let mut b_bits = [0u8; 32];
    let mut c_bits = [0u8; 32];
    let mut result_bits = [0u8; 32];
    let mut result: u32 = 0;

    for i in 0..32 {
        a_bits[i] = ((a >> i) & 1) as u8;
        b_bits[i] = ((b >> i) & 1) as u8;
        c_bits[i] = ((c >> i) & 1) as u8;
    }

    for i in 0..32 {
        let count_1 = a_bits[i] + b_bits[i] + c_bits[i];
        result_bits[i] = if count_1 > 1 { 1 } else { 0 };
    }

    for i in 0..32 {
        result += (result_bits[i] as u32) << i;
    }

    return result;
}
