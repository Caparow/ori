import { Failure } from "./typescript/ori/api/Failure";
import { BaboonCodecContext } from "./typescript/BaboonSharedRuntime";

export * from "./typescript/ori/api/index";
export { BaboonCodecContext, BaboonBinReader, BaboonBinWriter, BinTools } from "./typescript/BaboonSharedRuntime";

// Generated TypeScript string decoders use type assertions. Protocol errors can also be JSON.
export function decodeFailure(message: string): Failure {
    const wire = JSON.parse(message);
    const failure = Failure.jsonCodec().decode(BaboonCodecContext.Default, wire);
    const { code, message: text, fix } = failure;
    if (typeof code !== "string" || typeof text !== "string" || typeof fix !== "string") {
        throw new TypeError("Expected an Ori failure");
    }
    return failure;
}
