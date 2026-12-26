import { readFileSync } from 'node:fs';
import { CosmoError, load } from './cosmo.js';

const m = await load(readFileSync(process.argv[2]));
const params = { h0: 70, om0: 0.3, tCmb0: 2.725, nEff: 3.046 };
const { ode0, or0, ok0 } = m.f64.model(params);
console.log(`model: ode0 ${ode0.toPrecision(15)}, or0 ${or0.toPrecision(15)}, ok0 ${ok0}`);
const d = m.f64.luminosityDistance(params, 1);
console.log(`luminosity distance at z 1: ${d.toPrecision(15)} Mpc`);
console.log(`age at z 0: ${m.f64.age(params, 0).toPrecision(15)} Gyr`);
console.log(`redshift at that luminosity distance: ${m.f64.redshiftAtLuminosityDistance(params, d)}`);
console.log(`f32 luminosity distance at z 1: ${m.f32.luminosityDistance(params, 1).toPrecision(6)} Mpc`);
const curved = {
  flat: false, h0: 70, om0: 0.3, ode0: 0.6,
  darkEnergy: 'w0wa', w0: -0.9, wa: 0.1,
};
console.log(`curved w0wa comoving volume at z 1: ${m.f64.comovingVolume(curved, 1).toPrecision(15)} Mpc^3`);
try {
  m.f64.distanceModulus(params, 0);
  throw new Error('expected distanceModulus to fail at z 0');
} catch (error) {
  if (!(error instanceof CosmoError)) throw error;
  console.log(`distance modulus at z 0: status ${error.status} (${error.code}): ${error.reason}`);
}
