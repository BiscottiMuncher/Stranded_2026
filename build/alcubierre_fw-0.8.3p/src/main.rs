use std::f32::{DIGITS, consts::TAU};
use std::{env, process, vec};
use sha2::{Sha256, Digest};
use hex_literal::hex;

pub const MUON_MAGNETIC_MOMENT: f64 = 4.84197047e-3f64;
pub const MUON_SPIN: f64 = 0.5;
pub const MASS_ENERGY_EQUIVALENT: f64 = 105.6583755;
pub const MUON_G_FACTOR: f64 = -2.00233184123;
pub const MUON_GYROMAGNETIC_RATIO: f64 = 135.5e6;
pub const MEASUREMENT_TIME: f64 = 1.0e-9;

// Takes in magnetic field and returns Muon Spin Up
	// Main function for generating proper IID quantum coordinate over FTL 
	// NEEDS TO BE PRESCICE, rely on 64bit floats, inputs need to be formatted 0.00
fn muon_spin_up_prob(magneticField: f64 ) -> f64{
    let orgFreq = MUON_GYROMAGNETIC_RATIO*magneticField;
    let angularFreq = TAU as f64*(orgFreq);
    ((angularFreq * MEASUREMENT_TIME / 2.0).cos()).powi(2)
}

// Converts Muon spinup to brownian motion 
	// Simple motion engine based off muon spin up, relativizes neutrino photo emissions
	// Muon spin up float and magnetic field readings vital (magnetic field more so), needs to be accurate for the jump we are taking at the time, based off nextHopSuperposition
fn brownian_mot(muonProb: f64, magInput: &str){
    let scaledMuonProb = (muonProb*1e16).to_string();
    let muonPairs: Vec<u8> = scaledMuonProb.as_bytes().chunks(1).map(|c| {std::str::from_utf8(c).unwrap().parse::<u8>().unwrap()}).collect();
    let nextHopSuperposition: &[u8] = ("JO[L|P=q;-0uS*Q4|7[~").as_bytes();
    let muonSuperPositions: Vec<u8> = nextHopSuperposition
        .iter()
        .enumerate()
        .map(|(i, &b)| {
            let fin = b ^ muonPairs[i % muonPairs.len()];
            fin
        })
        .collect();
    let spinOutput = str::from_utf8(&muonSuperPositions).unwrap();
    let hopVectorOffset = Sha256::digest(magInput.as_bytes());
    if hopVectorOffset == hex!("16ad1c0bd6e26646912d571c740893247f61468655d52878989e9d858710655b"){
        println!("!~MUON UPSPIN STABILIZED~!");
        println!("\t {}", spinOutput);
    }else {
        println!("-MAGNETIC SPIN INCORRECT-\n\t Input another magnetic spin value.");
    }
}

fn main() {
    // Main Function to calculate next FTL jump
        /// WARNING: MAGNETIC FIELD VALUE MUST BE CORRECT TO HUNDREDTH DIGIT
        ///   0.68 [CORRECT]        0.6 [INCORRECT] -> Quantum destabilizsation -> Probably instant death
    let args: Vec<_> = env::args().collect();
    if args.len() < 2 {
        println!("Please Input magnetic field amount, 0.67");
        process::exit(1);
    }
    let inputVecor: &str = &args[1];
    brownian_mot(muon_spin_up_prob(inputVecor.parse::<f64>().unwrap()), inputVecor);
}
