use crate::dh_bus::BUS;
use crate::dh_cpu::CPU;
use crate::types::{CpuFlag, Opcode};

fn setup() -> (CPU, BUS) {
    let mut cpu = CPU::new();
    cpu.sp = 0xFD;
    let bus = BUS::new();
    (cpu, bus)
}

fn set_mem_operand(cpu: &mut CPU, bus: &mut BUS, opcode: u8, addr: u16, val: u8) {
    cpu.opcode = opcode;
    cpu.abs = addr;
    bus.write(addr, val);
}

#[test]
fn test_adc() {
    let (mut cpu, mut bus) = setup();
    cpu.a = 0x10;
    set_mem_operand(&mut cpu, &mut bus, 0x69, 0x0200, 0x20);
    assert_eq!(cpu.ADC(&mut bus), 1);
    assert_eq!(cpu.a, 0x30);
    assert_eq!(cpu.get_flag(CpuFlag::C), 0);
    assert_eq!(cpu.get_flag(CpuFlag::Z), 0);
    assert_eq!(cpu.get_flag(CpuFlag::V), 0);
    assert_eq!(cpu.get_flag(CpuFlag::N), 0);

    cpu.a = 0x7F;
    cpu.set_flag(CpuFlag::C, false);
    set_mem_operand(&mut cpu, &mut bus, 0x69, 0x0200, 0x01);
    cpu.ADC(&mut bus);
    assert_eq!(cpu.a, 0x80);
    assert_eq!(cpu.get_flag(CpuFlag::V), 1);
    assert_eq!(cpu.get_flag(CpuFlag::N), 1);

    cpu.a = 0xFF;
    cpu.set_flag(CpuFlag::C, true);
    set_mem_operand(&mut cpu, &mut bus, 0x69, 0x0200, 0x00);
    cpu.ADC(&mut bus);
    assert_eq!(cpu.a, 0x00);
    assert_eq!(cpu.get_flag(CpuFlag::C), 1);
    assert_eq!(cpu.get_flag(CpuFlag::Z), 1);
}

#[test]
fn test_and() {
    let (mut cpu, mut bus) = setup();
    cpu.a = 0b1100_1010;
    set_mem_operand(&mut cpu, &mut bus, 0x29, 0x0200, 0b1010_1111);
    assert_eq!(cpu.AND(&mut bus), 1);
    assert_eq!(cpu.a, 0b1000_1010);
    assert_eq!(cpu.get_flag(CpuFlag::Z), 0);
    assert_eq!(cpu.get_flag(CpuFlag::N), 1);

    set_mem_operand(&mut cpu, &mut bus, 0x29, 0x0200, 0x00);
    cpu.AND(&mut bus);
    assert_eq!(cpu.a, 0x00);
    assert_eq!(cpu.get_flag(CpuFlag::Z), 1);
    assert_eq!(cpu.get_flag(CpuFlag::N), 0);
}

#[test]
fn test_asl() {
    let (mut cpu, mut bus) = setup();
    set_mem_operand(&mut cpu, &mut bus, 0x0E, 0x0200, 0b1001_0010);
    assert_eq!(cpu.ASL(&mut bus), 0);
    assert_eq!(bus.read(0x0200, false), 0b0010_0100);
    assert_eq!(cpu.get_flag(CpuFlag::C), 1);
    assert_eq!(cpu.get_flag(CpuFlag::Z), 0);
    assert_eq!(cpu.get_flag(CpuFlag::N), 0);

    cpu.opcode = 0x0A;
    cpu.fetched = 0b0100_0000;
    assert_eq!(cpu.ASL(&mut bus), 0);
    assert_eq!(cpu.a, 0b1000_0000);
    assert_eq!(cpu.get_flag(CpuFlag::C), 0);
    assert_eq!(cpu.get_flag(CpuFlag::N), 1);
}

#[test]
fn test_bcc() {
    let (mut cpu, mut bus) = setup();
    cpu.pc = 0x1000;
    cpu.rel = 0x05;
    cpu.cycles = 0;
    cpu.set_flag(CpuFlag::C, false);
    assert_eq!(cpu.BCC(&mut bus), 0);
    assert_eq!(cpu.pc, 0x1005);
    assert_eq!(cpu.cycles, 1);

    cpu.set_flag(CpuFlag::C, true);
    cpu.rel = 0x10;
    cpu.BCC(&mut bus);
    assert_eq!(cpu.pc, 0x1005);
}

#[test]
fn test_bcs() {
    let (mut cpu, mut bus) = setup();
    cpu.pc = 0x10F0;
    cpu.rel = 0x20;
    cpu.cycles = 0;
    cpu.set_flag(CpuFlag::C, true);
    assert_eq!(cpu.BCS(&mut bus), 0);
    assert_eq!(cpu.pc, 0x1110);
    assert_eq!(cpu.cycles, 2);

    cpu.set_flag(CpuFlag::C, false);
    cpu.rel = 0x05;
    cpu.BCS(&mut bus);
    assert_eq!(cpu.pc, 0x1110);
}

#[test]
fn test_beq() {
    let (mut cpu, mut bus) = setup();
    cpu.pc = 0x1000;
    cpu.rel = 0x08;
    cpu.cycles = 0;
    cpu.set_flag(CpuFlag::Z, true);
    assert_eq!(cpu.BEQ(&mut bus), 0);
    assert_eq!(cpu.pc, 0x1008);
    assert_eq!(cpu.cycles, 1);

    cpu.set_flag(CpuFlag::Z, false);
    cpu.BEQ(&mut bus);
    assert_eq!(cpu.pc, 0x1008);
}

#[test]
fn test_bit() {
    let (mut cpu, mut bus) = setup();
    cpu.a = 0x0F;
    set_mem_operand(&mut cpu, &mut bus, 0x2C, 0x0200, 0b1100_0000);
    assert_eq!(cpu.BIT(&mut bus), 0);
    assert_eq!(cpu.get_flag(CpuFlag::Z), 1);
    assert_eq!(cpu.get_flag(CpuFlag::N), 1);
    assert_eq!(cpu.get_flag(CpuFlag::V), 1);
}

#[test]
fn test_bmi() {
    let (mut cpu, mut bus) = setup();
    cpu.pc = 0x2000;
    cpu.rel = 0x04;
    cpu.set_flag(CpuFlag::N, true);
    assert_eq!(cpu.BMI(&mut bus), 0);
    assert_eq!(cpu.pc, 0x2004);
}

#[test]
fn test_bne() {
    let (mut cpu, mut bus) = setup();
    cpu.pc = 0x2000;
    cpu.rel = 0x04;
    cpu.set_flag(CpuFlag::Z, false);
    assert_eq!(cpu.BNE(&mut bus), 0);
    assert_eq!(cpu.pc, 0x2004);
}

#[test]
fn test_bpl() {
    let (mut cpu, mut bus) = setup();
    cpu.pc = 0x2000;
    cpu.rel = 0x04;
    cpu.set_flag(CpuFlag::N, false);
    assert_eq!(cpu.BPL(&mut bus), 0);
    assert_eq!(cpu.pc, 0x2004);
}

#[test]
fn test_brk() {
    let (mut cpu, mut bus) = setup();
    cpu.pc = 0x1234;
    cpu.sp = 0xFD;
    bus.write(0xFFFE, 0x78);
    bus.write(0xFFFF, 0x56);
    assert_eq!(cpu.BRK(&mut bus), 0);
    assert_eq!(cpu.pc, 0x5678);
    assert_eq!(cpu.sp, 0xFA);
    assert_eq!(cpu.get_flag(CpuFlag::I), 1);
    assert_eq!(cpu.get_flag(CpuFlag::B), 1);
    assert_eq!(bus.read(0x01FD, false), 0x12);
    assert_eq!(bus.read(0x01FC, false), 0x35);
}

#[test]
fn test_bvc() {
    let (mut cpu, mut bus) = setup();
    cpu.pc = 0x2000;
    cpu.rel = 0x06;
    cpu.set_flag(CpuFlag::V, false);
    assert_eq!(cpu.BVC(&mut bus), 0);
    assert_eq!(cpu.pc, 0x2006);
}

#[test]
fn test_bvs() {
    let (mut cpu, mut bus) = setup();
    cpu.pc = 0x2000;
    cpu.rel = 0x06;
    cpu.set_flag(CpuFlag::V, true);
    assert_eq!(cpu.BVS(&mut bus), 0);
    assert_eq!(cpu.pc, 0x2006);
}

#[test]
fn test_clc_cld_cli_clv() {
    let (mut cpu, mut bus) = setup();
    cpu.set_flag(CpuFlag::C, true);
    cpu.set_flag(CpuFlag::D, true);
    cpu.set_flag(CpuFlag::I, true);
    cpu.set_flag(CpuFlag::V, true);
    assert_eq!(cpu.CLC(&mut bus), 0);
    assert_eq!(cpu.get_flag(CpuFlag::C), 0);
    assert_eq!(cpu.CLD(&mut bus), 0);
    assert_eq!(cpu.get_flag(CpuFlag::D), 0);
    assert_eq!(cpu.CLI(&mut bus), 0);
    assert_eq!(cpu.get_flag(CpuFlag::I), 0);
    assert_eq!(cpu.CLV(&mut bus), 0);
    assert_eq!(cpu.get_flag(CpuFlag::V), 0);
}

#[test]
fn test_cmp() {
    let (mut cpu, mut bus) = setup();
    cpu.a = 0x42;
    set_mem_operand(&mut cpu, &mut bus, 0xC9, 0x0200, 0x42);
    assert_eq!(cpu.CMP(&mut bus), 1);
    assert_eq!(cpu.get_flag(CpuFlag::C), 1);
    assert_eq!(cpu.get_flag(CpuFlag::Z), 1);
    assert_eq!(cpu.get_flag(CpuFlag::N), 0);

    set_mem_operand(&mut cpu, &mut bus, 0xC9, 0x0200, 0x50);
    cpu.CMP(&mut bus);
    assert_eq!(cpu.get_flag(CpuFlag::C), 0);
    assert_eq!(cpu.get_flag(CpuFlag::Z), 0);
    assert_eq!(cpu.get_flag(CpuFlag::N), 1);
}

#[test]
fn test_cpx() {
    let (mut cpu, mut bus) = setup();
    cpu.x = 0x10;
    set_mem_operand(&mut cpu, &mut bus, 0xE0, 0x0200, 0x05);
    assert_eq!(cpu.CPX(&mut bus), 0);
    assert_eq!(cpu.get_flag(CpuFlag::C), 1);
    assert_eq!(cpu.get_flag(CpuFlag::Z), 0);
    assert_eq!(cpu.get_flag(CpuFlag::N), 0);
}

#[test]
fn test_cpy() {
    let (mut cpu, mut bus) = setup();
    cpu.y = 0x10;
    set_mem_operand(&mut cpu, &mut bus, 0xC0, 0x0200, 0x10);
    assert_eq!(cpu.CPY(&mut bus), 0);
    assert_eq!(cpu.get_flag(CpuFlag::C), 1);
    assert_eq!(cpu.get_flag(CpuFlag::Z), 1);
    assert_eq!(cpu.get_flag(CpuFlag::N), 0);
}

#[test]
fn test_dec() {
    let (mut cpu, mut bus) = setup();
    set_mem_operand(&mut cpu, &mut bus, 0xCE, 0x0200, 0x01);
    assert_eq!(cpu.DEC(&mut bus), 0);
    assert_eq!(bus.read(0x0200, false), 0x00);
    assert_eq!(cpu.get_flag(CpuFlag::Z), 1);
    assert_eq!(cpu.get_flag(CpuFlag::N), 0);

    cpu.DEC(&mut bus);
    assert_eq!(bus.read(0x0200, false), 0xFF);
    assert_eq!(cpu.get_flag(CpuFlag::N), 1);
}

#[test]
fn test_dex() {
    let (mut cpu, mut bus) = setup();
    cpu.x = 0x01;
    assert_eq!(cpu.DEX(&mut bus), 0);
    assert_eq!(cpu.x, 0x00);
    assert_eq!(cpu.get_flag(CpuFlag::Z), 1);
    cpu.DEX(&mut bus);
    assert_eq!(cpu.x, 0xFF);
    assert_eq!(cpu.get_flag(CpuFlag::N), 1);
}

#[test]
fn test_dey() {
    let (mut cpu, mut bus) = setup();
    cpu.y = 0x01;
    assert_eq!(cpu.DEY(&mut bus), 0);
    assert_eq!(cpu.y, 0x00);
    assert_eq!(cpu.get_flag(CpuFlag::Z), 1);
    cpu.DEY(&mut bus);
    assert_eq!(cpu.y, 0xFF);
    assert_eq!(cpu.get_flag(CpuFlag::N), 1);
}

#[test]
fn test_eor() {
    let (mut cpu, mut bus) = setup();
    cpu.a = 0xFF;
    set_mem_operand(&mut cpu, &mut bus, 0x49, 0x0200, 0x0F);
    assert_eq!(cpu.EOR(&mut bus), 1);
    assert_eq!(cpu.a, 0xF0);
    assert_eq!(cpu.get_flag(CpuFlag::N), 1);
    assert_eq!(cpu.get_flag(CpuFlag::Z), 0);
}

#[test]
fn test_inc() {
    let (mut cpu, mut bus) = setup();
    set_mem_operand(&mut cpu, &mut bus, 0xEE, 0x0200, 0xFF);
    assert_eq!(cpu.INC(&mut bus), 0);
    assert_eq!(bus.read(0x0200, false), 0x00);
    assert_eq!(cpu.get_flag(CpuFlag::Z), 1);
}

#[test]
fn test_inx() {
    let (mut cpu, mut bus) = setup();
    cpu.x = 0x7F;
    assert_eq!(cpu.INX(&mut bus), 0);
    assert_eq!(cpu.x, 0x80);
    assert_eq!(cpu.get_flag(CpuFlag::N), 1);
}

#[test]
fn test_iny() {
    let (mut cpu, mut bus) = setup();
    cpu.y = 0xFF;
    assert_eq!(cpu.INY(&mut bus), 0);
    assert_eq!(cpu.y, 0x00);
    assert_eq!(cpu.get_flag(CpuFlag::Z), 1);
}

#[test]
fn test_jmp() {
    let (mut cpu, mut bus) = setup();
    cpu.abs = 0x8042;
    assert_eq!(cpu.JMP(&mut bus), 0);
    assert_eq!(cpu.pc, 0x8042);
}

#[test]
fn test_jsr_and_rts() {
    let (mut cpu, mut bus) = setup();
    cpu.pc = 0x8003;
    cpu.sp = 0xFD;
    cpu.abs = 0x9000;
    assert_eq!(cpu.JSR(&mut bus), 0);
    assert_eq!(cpu.pc, 0x9000);
    assert_eq!(cpu.sp, 0xFB);

    assert_eq!(cpu.RTS(&mut bus), 0);
    assert_eq!(cpu.pc, 0x8003);
    assert_eq!(cpu.sp, 0xFD);
}

#[test]
fn test_lda() {
    let (mut cpu, mut bus) = setup();
    set_mem_operand(&mut cpu, &mut bus, 0xA9, 0x0200, 0x80);
    assert_eq!(cpu.LDA(&mut bus), 1);
    assert_eq!(cpu.a, 0x80);
    assert_eq!(cpu.get_flag(CpuFlag::N), 1);
    assert_eq!(cpu.get_flag(CpuFlag::Z), 0);
}

#[test]
fn test_ldx() {
    let (mut cpu, mut bus) = setup();
    set_mem_operand(&mut cpu, &mut bus, 0xA2, 0x0200, 0x00);
    assert_eq!(cpu.LDX(&mut bus), 1);
    assert_eq!(cpu.x, 0x00);
    assert_eq!(cpu.get_flag(CpuFlag::Z), 1);
}

#[test]
fn test_ldy() {
    let (mut cpu, mut bus) = setup();
    set_mem_operand(&mut cpu, &mut bus, 0xA0, 0x0200, 0x42);
    assert_eq!(cpu.LDY(&mut bus), 1);
    assert_eq!(cpu.y, 0x42);
    assert_eq!(cpu.get_flag(CpuFlag::Z), 0);
    assert_eq!(cpu.get_flag(CpuFlag::N), 0);
}

#[test]
fn test_lsr() {
    let (mut cpu, mut bus) = setup();
    set_mem_operand(&mut cpu, &mut bus, 0x4E, 0x0200, 0b0000_0011);
    assert_eq!(cpu.LSR(&mut bus), 0);
    assert_eq!(bus.read(0x0200, false), 0b0000_0001);
    assert_eq!(cpu.get_flag(CpuFlag::C), 1);
    assert_eq!(cpu.get_flag(CpuFlag::Z), 0);
    assert_eq!(cpu.get_flag(CpuFlag::N), 0);

    cpu.opcode = 0x4A;
    cpu.fetched = 0b0000_0001;
    cpu.LSR(&mut bus);
    assert_eq!(cpu.a, 0x00);
    assert_eq!(cpu.get_flag(CpuFlag::C), 1);
    assert_eq!(cpu.get_flag(CpuFlag::Z), 1);
}

#[test]
fn test_nop() {
    let (mut cpu, mut bus) = setup();
    cpu.opcode = 0xEA;
    assert_eq!(cpu.NOP(&mut bus), 0);
    for op in [0x1C, 0x3C, 0x5C, 0x7C, 0xDC, 0xFC] {
        cpu.opcode = op;
        assert_eq!(cpu.NOP(&mut bus), 1);
    }
}

#[test]
fn test_ora() {
    let (mut cpu, mut bus) = setup();
    cpu.a = 0b0000_1111;
    set_mem_operand(&mut cpu, &mut bus, 0x09, 0x0200, 0b1010_0000);
    assert_eq!(cpu.ORA(&mut bus), 1);
    assert_eq!(cpu.a, 0b1010_1111);
    assert_eq!(cpu.get_flag(CpuFlag::N), 1);
    assert_eq!(cpu.get_flag(CpuFlag::Z), 0);
}

#[test]
fn test_pha_and_pla() {
    let (mut cpu, mut bus) = setup();
    cpu.a = 0x5A;
    assert_eq!(cpu.PHA(&mut bus), 0);
    assert_eq!(cpu.sp, 0xFC);

    cpu.a = 0x00;
    assert_eq!(cpu.PLA(&mut bus), 0);
    assert_eq!(cpu.a, 0x5A);
    assert_eq!(cpu.sp, 0xFD);
    assert_eq!(cpu.get_flag(CpuFlag::Z), 0);
    assert_eq!(cpu.get_flag(CpuFlag::N), 0);
}

#[test]
fn test_php_and_plp() {
    let (mut cpu, mut bus) = setup();
    cpu.status = CpuFlag::C as u8 | CpuFlag::Z as u8;
    assert_eq!(cpu.PHP(&mut bus), 0);
    assert_eq!(cpu.sp, 0xFC);
    assert_eq!(
        bus.read(0x01FD, false),
        CpuFlag::C as u8 | CpuFlag::Z as u8 | CpuFlag::B as u8 | CpuFlag::U as u8
    );
    assert_eq!(cpu.get_flag(CpuFlag::B), 0);
    assert_eq!(cpu.get_flag(CpuFlag::U), 0);

    cpu.status = 0x00;
    assert_eq!(cpu.PLP(&mut bus), 0);
    assert_eq!(cpu.sp, 0xFD);
    assert_eq!(cpu.get_flag(CpuFlag::C), 1);
    assert_eq!(cpu.get_flag(CpuFlag::Z), 1);
    assert_eq!(cpu.get_flag(CpuFlag::U), 1);
}

#[test]
fn test_rol() {
    let (mut cpu, mut bus) = setup();
    cpu.set_flag(CpuFlag::C, true);
    set_mem_operand(&mut cpu, &mut bus, 0x2E, 0x0200, 0b1000_0000);
    assert_eq!(cpu.ROL(&mut bus), 0);
    assert_eq!(bus.read(0x0200, false), 0b0000_0001);
    assert_eq!(cpu.get_flag(CpuFlag::C), 1);
    assert_eq!(cpu.get_flag(CpuFlag::Z), 0);
    assert_eq!(cpu.get_flag(CpuFlag::N), 0);
}

#[test]
fn test_ror() {
    let (mut cpu, mut bus) = setup();
    cpu.set_flag(CpuFlag::C, true);
    set_mem_operand(&mut cpu, &mut bus, 0x6E, 0x0200, 0b0000_0001);
    assert_eq!(cpu.ROR(&mut bus), 0);
    assert_eq!(bus.read(0x0200, false), 0b1000_0000);
    assert_eq!(cpu.get_flag(CpuFlag::C), 1);
    assert_eq!(cpu.get_flag(CpuFlag::N), 1);
}

#[test]
fn test_rti() {
    let (mut cpu, mut bus) = setup();
    cpu.sp = 0xFA;
    bus.write(0x01FB, CpuFlag::C as u8 | CpuFlag::B as u8 | CpuFlag::U as u8);
    bus.write(0x01FC, 0x34);
    bus.write(0x01FD, 0x12);
    assert_eq!(cpu.RTI(&mut bus), 0);
    assert_eq!(cpu.pc, 0x1234);
    assert_eq!(cpu.sp, 0xFD);
    assert_eq!(cpu.get_flag(CpuFlag::C), 1);
    assert_eq!(cpu.get_flag(CpuFlag::B), 0);
    assert_eq!(cpu.get_flag(CpuFlag::U), 0);
}

#[test]
fn test_sbc() {
    let (mut cpu, mut bus) = setup();
    cpu.a = 0x50;
    cpu.set_flag(CpuFlag::C, true);
    set_mem_operand(&mut cpu, &mut bus, 0xE9, 0x0200, 0x20);
    assert_eq!(cpu.SBC(&mut bus), 1);
    assert_eq!(cpu.a, 0x30);
    assert_eq!(cpu.get_flag(CpuFlag::C), 1);
    assert_eq!(cpu.get_flag(CpuFlag::Z), 0);
    assert_eq!(cpu.get_flag(CpuFlag::N), 0);
}

#[test]
fn test_sec_sed_sei() {
    let (mut cpu, mut bus) = setup();
    assert_eq!(cpu.SEC(&mut bus), 0);
    assert_eq!(cpu.get_flag(CpuFlag::C), 1);
    assert_eq!(cpu.SED(&mut bus), 0);
    assert_eq!(cpu.get_flag(CpuFlag::D), 1);
    assert_eq!(cpu.SEI(&mut bus), 0);
    assert_eq!(cpu.get_flag(CpuFlag::I), 1);
}

#[test]
fn test_sta_stx_sty() {
    let (mut cpu, mut bus) = setup();
    cpu.a = 0x11;
    cpu.x = 0x22;
    cpu.y = 0x33;

    cpu.abs = 0x0200;
    assert_eq!(cpu.STA(&mut bus), 0);
    assert_eq!(bus.read(0x0200, false), 0x11);

    cpu.abs = 0x0201;
    assert_eq!(cpu.STX(&mut bus), 0);
    assert_eq!(bus.read(0x0201, false), 0x22);

    cpu.abs = 0x0202;
    assert_eq!(cpu.STY(&mut bus), 0);
    assert_eq!(bus.read(0x0202, false), 0x33);
}

#[test]
fn test_transfers() {
    let (mut cpu, mut bus) = setup();
    cpu.a = 0x80;
    assert_eq!(cpu.TAX(&mut bus), 0);
    assert_eq!(cpu.x, 0x80);
    assert_eq!(cpu.get_flag(CpuFlag::N), 1);

    assert_eq!(cpu.TAY(&mut bus), 0);
    assert_eq!(cpu.y, 0x80);
    assert_eq!(cpu.get_flag(CpuFlag::N), 1);

    cpu.sp = 0x00;
    assert_eq!(cpu.TSX(&mut bus), 0);
    assert_eq!(cpu.x, 0x00);
    assert_eq!(cpu.get_flag(CpuFlag::Z), 1);

    cpu.x = 0x42;
    assert_eq!(cpu.TXA(&mut bus), 0);
    assert_eq!(cpu.a, 0x42);
    assert_eq!(cpu.get_flag(CpuFlag::Z), 0);
    assert_eq!(cpu.get_flag(CpuFlag::N), 0);

    cpu.x = 0xFE;
    assert_eq!(cpu.TXS(&mut bus), 0);
    assert_eq!(cpu.sp, 0xFE);

    cpu.y = 0x7F;
    assert_eq!(cpu.TYA(&mut bus), 0);
    assert_eq!(cpu.a, 0x7F);
    assert_eq!(cpu.get_flag(CpuFlag::Z), 0);
    assert_eq!(cpu.get_flag(CpuFlag::N), 0);
}

#[test]
fn test_xxx() {
    let (mut cpu, mut bus) = setup();
    assert_eq!(cpu.XXX(&mut bus), 0);
}
