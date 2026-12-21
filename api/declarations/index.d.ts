import { Failure } from "./typescript/ori/api/Failure";
export * from "./typescript/ori/api/index";
export { BaboonCodecContext, BaboonBinReader, BaboonBinWriter, BinTools } from "./typescript/BaboonSharedRuntime";
export declare function decodeFailure(message: string): Failure;
