import { type BaboonGeneratedLatest } from '../../BaboonSharedRuntime';
import { BaboonBinReader, BaboonBinWriter, BaboonCodecContext, Lazy } from '../../BaboonSharedRuntime';
export declare class Highlight implements BaboonGeneratedLatest {
    private readonly _startByte;
    private readonly _endByte;
    constructor(startByte: bigint, endByte: bigint);
    get startByte(): bigint;
    get endByte(): bigint;
    toJSON(): Record<string, unknown>;
    with(overrides: {
        startByte?: bigint;
        endByte?: bigint;
    }): Highlight;
    static fromPlain(obj: {
        startByte: bigint;
        endByte: bigint;
    }): Highlight;
    static readonly BaboonDomainVersion = "1.0.0";
    baboonDomainVersion(): string;
    static readonly BaboonDomainIdentifier = "ori.api";
    baboonDomainIdentifier(): string;
    static readonly BaboonTypeIdentifier = "ori.api/:#Highlight";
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
    static jsonCodec(): Highlight_JsonCodec;
    static binCodec(): Highlight_UEBACodec;
}
export declare class Highlight_JsonCodec {
    encode(ctx: BaboonCodecContext, value: Highlight): unknown;
    decode(ctx: BaboonCodecContext, json: unknown): Highlight;
    static readonly BaboonDomainVersion = "1.0.0";
    baboonDomainVersion(): string;
    static readonly BaboonDomainIdentifier = "ori.api";
    baboonDomainIdentifier(): string;
    static readonly BaboonTypeIdentifier = "ori.api/:#Highlight";
    baboonTypeIdentifier(): string;
    static lazyInstance: Lazy<Highlight_JsonCodec>;
    static get instance(): Highlight_JsonCodec;
}
export declare class Highlight_UEBACodec {
    encode(ctx: BaboonCodecContext, value: Highlight, writer: BaboonBinWriter): void;
    decode(ctx: BaboonCodecContext, reader: BaboonBinReader): Highlight;
    static readonly BaboonDomainVersion = "1.0.0";
    baboonDomainVersion(): string;
    static readonly BaboonDomainIdentifier = "ori.api";
    baboonDomainIdentifier(): string;
    static readonly BaboonTypeIdentifier = "ori.api/:#Highlight";
    baboonTypeIdentifier(): string;
    static lazyInstance: Lazy<Highlight_UEBACodec>;
    static get instance(): Highlight_UEBACodec;
}
