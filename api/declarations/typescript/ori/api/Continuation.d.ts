import { type BaboonGeneratedLatest } from '../../BaboonSharedRuntime';
import { BaboonBinReader, BaboonBinWriter, BaboonCodecContext, Lazy } from '../../BaboonSharedRuntime';
export declare class Continuation implements BaboonGeneratedLatest {
    private readonly _field;
    private readonly _encoding;
    private readonly _offset;
    private readonly _total;
    private readonly _cursor;
    constructor(field: string, encoding: string | undefined, offset: bigint, total: bigint, cursor: string);
    get field(): string;
    get encoding(): string | undefined;
    get offset(): bigint;
    get total(): bigint;
    get cursor(): string;
    toJSON(): Record<string, unknown>;
    with(overrides: {
        field?: string;
        encoding?: string | undefined;
        offset?: bigint;
        total?: bigint;
        cursor?: string;
    }): Continuation;
    static fromPlain(obj: {
        field: string;
        encoding: string | undefined;
        offset: bigint;
        total: bigint;
        cursor: string;
    }): Continuation;
    static readonly BaboonDomainVersion = "1.0.0";
    baboonDomainVersion(): string;
    static readonly BaboonDomainIdentifier = "ori.api";
    baboonDomainIdentifier(): string;
    static readonly BaboonTypeIdentifier = "ori.api/:#Continuation";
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
    static jsonCodec(): Continuation_JsonCodec;
    static binCodec(): Continuation_UEBACodec;
}
export declare class Continuation_JsonCodec {
    encode(ctx: BaboonCodecContext, value: Continuation): unknown;
    decode(ctx: BaboonCodecContext, json: unknown): Continuation;
    static readonly BaboonDomainVersion = "1.0.0";
    baboonDomainVersion(): string;
    static readonly BaboonDomainIdentifier = "ori.api";
    baboonDomainIdentifier(): string;
    static readonly BaboonTypeIdentifier = "ori.api/:#Continuation";
    baboonTypeIdentifier(): string;
    static lazyInstance: Lazy<Continuation_JsonCodec>;
    static get instance(): Continuation_JsonCodec;
}
export declare class Continuation_UEBACodec {
    encode(ctx: BaboonCodecContext, value: Continuation, writer: BaboonBinWriter): void;
    decode(ctx: BaboonCodecContext, reader: BaboonBinReader): Continuation;
    static readonly BaboonDomainVersion = "1.0.0";
    baboonDomainVersion(): string;
    static readonly BaboonDomainIdentifier = "ori.api";
    baboonDomainIdentifier(): string;
    static readonly BaboonTypeIdentifier = "ori.api/:#Continuation";
    baboonTypeIdentifier(): string;
    static lazyInstance: Lazy<Continuation_UEBACodec>;
    static get instance(): Continuation_UEBACodec;
}
