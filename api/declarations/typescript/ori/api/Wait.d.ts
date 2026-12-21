import { type BaboonGeneratedLatest } from '../../BaboonSharedRuntime';
import { BaboonBinReader, BaboonBinWriter, BaboonCodecContext, Lazy } from '../../BaboonSharedRuntime';
export declare class Wait implements BaboonGeneratedLatest {
    private readonly _key;
    private readonly _reason;
    constructor(key: string | undefined, reason: string | undefined);
    get key(): string | undefined;
    get reason(): string | undefined;
    toJSON(): Record<string, unknown>;
    with(overrides: {
        key?: string | undefined;
        reason?: string | undefined;
    }): Wait;
    static fromPlain(obj: {
        key: string | undefined;
        reason: string | undefined;
    }): Wait;
    static readonly BaboonDomainVersion = "1.0.0";
    baboonDomainVersion(): string;
    static readonly BaboonDomainIdentifier = "ori.api";
    baboonDomainIdentifier(): string;
    static readonly BaboonTypeIdentifier = "ori.api/:#Wait";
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
    static jsonCodec(): Wait_JsonCodec;
    static binCodec(): Wait_UEBACodec;
}
export declare class Wait_JsonCodec {
    encode(ctx: BaboonCodecContext, value: Wait): unknown;
    decode(ctx: BaboonCodecContext, json: unknown): Wait;
    static readonly BaboonDomainVersion = "1.0.0";
    baboonDomainVersion(): string;
    static readonly BaboonDomainIdentifier = "ori.api";
    baboonDomainIdentifier(): string;
    static readonly BaboonTypeIdentifier = "ori.api/:#Wait";
    baboonTypeIdentifier(): string;
    static lazyInstance: Lazy<Wait_JsonCodec>;
    static get instance(): Wait_JsonCodec;
}
export declare class Wait_UEBACodec {
    encode(ctx: BaboonCodecContext, value: Wait, writer: BaboonBinWriter): void;
    decode(ctx: BaboonCodecContext, reader: BaboonBinReader): Wait;
    static readonly BaboonDomainVersion = "1.0.0";
    baboonDomainVersion(): string;
    static readonly BaboonDomainIdentifier = "ori.api";
    baboonDomainIdentifier(): string;
    static readonly BaboonTypeIdentifier = "ori.api/:#Wait";
    baboonTypeIdentifier(): string;
    static lazyInstance: Lazy<Wait_UEBACodec>;
    static get instance(): Wait_UEBACodec;
}
