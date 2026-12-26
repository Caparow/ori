import { type BaboonGeneratedLatest } from '../../BaboonSharedRuntime';
import { BaboonBinReader, BaboonBinWriter, BaboonCodecContext, Lazy } from '../../BaboonSharedRuntime';
export declare class TagCount implements BaboonGeneratedLatest {
    private readonly _tag;
    private readonly _count;
    constructor(tag: string, count: bigint);
    get tag(): string;
    get count(): bigint;
    toJSON(): Record<string, unknown>;
    with(overrides: {
        tag?: string;
        count?: bigint;
    }): TagCount;
    static fromPlain(obj: {
        tag: string;
        count: bigint;
    }): TagCount;
    static readonly BaboonDomainVersion = "1.0.0";
    baboonDomainVersion(): string;
    static readonly BaboonDomainIdentifier = "ori.api";
    baboonDomainIdentifier(): string;
    static readonly BaboonTypeIdentifier = "ori.api/:#TagCount";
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
    static jsonCodec(): TagCount_JsonCodec;
    static binCodec(): TagCount_UEBACodec;
}
export declare class TagCount_JsonCodec {
    encode(ctx: BaboonCodecContext, value: TagCount): unknown;
    decode(ctx: BaboonCodecContext, json: unknown): TagCount;
    static readonly BaboonDomainVersion = "1.0.0";
    baboonDomainVersion(): string;
    static readonly BaboonDomainIdentifier = "ori.api";
    baboonDomainIdentifier(): string;
    static readonly BaboonTypeIdentifier = "ori.api/:#TagCount";
    baboonTypeIdentifier(): string;
    static lazyInstance: Lazy<TagCount_JsonCodec>;
    static get instance(): TagCount_JsonCodec;
}
export declare class TagCount_UEBACodec {
    encode(ctx: BaboonCodecContext, value: TagCount, writer: BaboonBinWriter): void;
    decode(ctx: BaboonCodecContext, reader: BaboonBinReader): TagCount;
    static readonly BaboonDomainVersion = "1.0.0";
    baboonDomainVersion(): string;
    static readonly BaboonDomainIdentifier = "ori.api";
    baboonDomainIdentifier(): string;
    static readonly BaboonTypeIdentifier = "ori.api/:#TagCount";
    baboonTypeIdentifier(): string;
    static lazyInstance: Lazy<TagCount_UEBACodec>;
    static get instance(): TagCount_UEBACodec;
}
