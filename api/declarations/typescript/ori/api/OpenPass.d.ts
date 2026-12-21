import { type BaboonGeneratedLatest } from '../../BaboonSharedRuntime';
import { BaboonBinReader, BaboonBinWriter, BaboonCodecContext, Lazy } from '../../BaboonSharedRuntime';
export declare class OpenPass implements BaboonGeneratedLatest {
    private readonly _key;
    private readonly _round;
    private readonly _assignment;
    constructor(key: string, round: bigint, assignment: string);
    get key(): string;
    get round(): bigint;
    get assignment(): string;
    toJSON(): Record<string, unknown>;
    with(overrides: {
        key?: string;
        round?: bigint;
        assignment?: string;
    }): OpenPass;
    static fromPlain(obj: {
        key: string;
        round: bigint;
        assignment: string;
    }): OpenPass;
    static readonly BaboonDomainVersion = "1.0.0";
    baboonDomainVersion(): string;
    static readonly BaboonDomainIdentifier = "ori.api";
    baboonDomainIdentifier(): string;
    static readonly BaboonTypeIdentifier = "ori.api/:#OpenPass";
    baboonTypeIdentifier(): string;
    static readonly BaboonSameInVersions: string[];
    baboonSameInVersions(): string[];
    static readonly BaboonForwardReadable: {
        readonly [version: string]: string;
    };
    baboonForwardReadable(): {
        readonly [version: string]: string;
    };
    static readonly BaboonMinReaderVersions: {
        readonly [tier: string]: string;
    };
    baboonMinReaderVersions(): {
        readonly [tier: string]: string;
    };
    static jsonCodec(): OpenPass_JsonCodec;
    static binCodec(): OpenPass_UEBACodec;
}
export declare class OpenPass_JsonCodec {
    encode(ctx: BaboonCodecContext, value: OpenPass): unknown;
    decode(ctx: BaboonCodecContext, json: unknown): OpenPass;
    static readonly BaboonDomainVersion = "1.0.0";
    baboonDomainVersion(): string;
    static readonly BaboonDomainIdentifier = "ori.api";
    baboonDomainIdentifier(): string;
    static readonly BaboonTypeIdentifier = "ori.api/:#OpenPass";
    baboonTypeIdentifier(): string;
    static lazyInstance: Lazy<OpenPass_JsonCodec>;
    static get instance(): OpenPass_JsonCodec;
}
export declare class OpenPass_UEBACodec {
    encode(ctx: BaboonCodecContext, value: OpenPass, writer: BaboonBinWriter): void;
    decode(ctx: BaboonCodecContext, reader: BaboonBinReader): OpenPass;
    static readonly BaboonDomainVersion = "1.0.0";
    baboonDomainVersion(): string;
    static readonly BaboonDomainIdentifier = "ori.api";
    baboonDomainIdentifier(): string;
    static readonly BaboonTypeIdentifier = "ori.api/:#OpenPass";
    baboonTypeIdentifier(): string;
    static lazyInstance: Lazy<OpenPass_UEBACodec>;
    static get instance(): OpenPass_UEBACodec;
}
