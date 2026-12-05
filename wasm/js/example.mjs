import { readFile } from "node:fs/promises";
import { ExtremeError, load } from "./extreme.js";

const module = await load(await readFile(process.argv[2]));
console.log(`gevCdf: ${module.f64.gevCdf(0, 0, 1, 0)}`);
console.log(`gpdQuantile (f32): ${module.f32.gpdQuantile(0.9, 0, 2, 0.1)}`);
console.log(`gevReturnLevel: ${module.f64.gevReturnLevel(100, 10, 2, 0.1)}`);
console.log(`sampleLMoments: ${JSON.stringify(module.f64.sampleLMoments([1, 2, 4, 7, 11]))}`);
console.log(`meanExcess: ${module.f64.meanExcess(3, [1, 2, 4, 7, 11])}`);
try {
  module.f64.gevPdf(0, 0, -1, 0);
} catch (error) {
  if (!(error instanceof ExtremeError)) throw error;
  console.log(`gevPdf error: status=${error.status} code=${error.code} input=${error.input} reason=${error.reason}`);
}
