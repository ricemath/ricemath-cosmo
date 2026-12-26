import { readFileSync } from "node:fs";
import { load } from "../../wasm/js/cosmo.js";
import { setEngine } from "../src/engine.ts";
import {
  age,
  comoving_distance,
  comoving_volume,
  distance_modulus,
  e_function,
  halo_radius_kpc,
  nfw_circular_velocity_km_s,
  omega_matter,
  redshift_at_comoving_distance,
} from "../src/functions.ts";

const path = process.argv[2];
if (!path) throw new Error("usage: example.ts <module.wasm>");
setEngine(await load(readFileSync(path)));
const c = [[70, 0.3, 0.7]];
const rows: [string, () => number][] = [
  ["=COSMO.E_FUNCTION(A1:C1,1)", (): number => e_function(c, 1)],
  ["=COSMO.OMEGA_MATTER(A1:C1,1)", (): number => omega_matter(c, 1)],
  ["=COSMO.COMOVING_DISTANCE(A1:C1,1)", (): number => comoving_distance(c, 1)],
  ["=COSMO.AGE(A1:C1,1)", (): number => age(c, 1)],
  ["=COSMO.COMOVING_VOLUME(A1:C1,1)", (): number => comoving_volume(c, 1)],
  ["=COSMO.DISTANCE_MODULUS(A1:C1,0)", (): number => distance_modulus(c, 0)],
  ["=COSMO.HALO_RADIUS_KPC(A1:C1,1,1E12,200)", (): number => halo_radius_kpc(c, 1, 1e12, 200)],
  [
    "=COSMO.NFW_CIRCULAR_VELOCITY_KM_S(1E12,200,5,50)",
    (): number => nfw_circular_velocity_km_s(1e12, 200, 5, 50),
  ],
  [
    "=COSMO.REDSHIFT_AT_COMOVING_DISTANCE(A1:C1,5E-324)",
    (): number => redshift_at_comoving_distance(c, Number.MIN_VALUE),
  ],
];
console.log("Formula | Cell value / hover message");
for (const [formula, evaluate] of rows) {
  let cell: string;
  try {
    cell = evaluate().toPrecision(12);
  } catch (error) {
    if (!(error instanceof Error) || !/^#(?:NUM!|VALUE!)/u.test(error.message)) throw error;
    cell = error.message;
  }
  console.log(`${formula} | ${cell}`);
}
