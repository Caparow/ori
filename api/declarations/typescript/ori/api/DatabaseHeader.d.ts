import { type BaboonGeneratedLatest } from '../../BaboonSharedRuntime';
import { BaboonBinReader, BaboonBinWriter, BaboonCodecContext, Lazy } from '../../BaboonSharedRuntime';
export declare class DatabaseHeader implements BaboonGeneratedLatest {
    private readonly _applicationId;
    private readonly _version;
    constructor(applicationId: bigint, version: bigint);
    get applicationId(): bigint;
    get version(): bigint;
    toJSON(): Record<string, unknown>;
    with(overrides: {
        applicationId?: bigint;
        version?: bigint;
    }): DatabaseHeader;
    static fromPlain(obj: {
        applicationId: bigint;
        version: bigint;
    }): DatabaseHeader;
    static readonly BaboonDomainVersion = "1.0.0";
    baboonDomainVersion(): string;
    static readonly BaboonDomainIdentifier = "ori.api";
    baboonDomainIdentifier(): string;
    static readonly BaboonTypeIdentifier = "ori.api/:#DatabaseHeader";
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
    static jsonCodec(): DatabaseHeader_JsonCodec;
    static binCodec(): DatabaseHeader_UEBACodec;
}
export declare class DatabaseHeader_JsonCodec {
    encode(ctx: BaboonCodecContext, value: DatabaseHeader): unknown;
    decode(ctx: BaboonCodecContext, json: unknown): DatabaseHeader;
    static readonly BaboonDomainVersion = "1.0.0";
    baboonDomainVersion(): string;
    static readonly BaboonDomainIdentifier = "ori.api";
    baboonDomainIdentifier(): string;
    static readonly BaboonTypeIdentifier = "ori.api/:#DatabaseHeader";
    baboonTypeIdentifier(): string;
    static lazyInstance: Lazy<DatabaseHeader_JsonCodec>;
    static get instance(): DatabaseHeader_JsonCodec;
}
export declare class DatabaseHeader_UEBACodec {
    encode(ctx: BaboonCodecContext, value: DatabaseHeader, writer: BaboonBinWriter): void;
    decode(ctx: BaboonCodecContext, reader: BaboonBinReader): DatabaseHeader;
    static readonly BaboonDomainVersion = "1.0.0";
    baboonDomainVersion(): string;
    static readonly BaboonDomainIdentifier = "ori.api";
    baboonDomainIdentifier(): string;
    static readonly BaboonTypeIdentifier = "ori.api/:#DatabaseHeader";
    baboonTypeIdentifier(): string;
    static lazyInstance: Lazy<DatabaseHeader_UEBACodec>;
    static get instance(): DatabaseHeader_UEBACodec;
}
