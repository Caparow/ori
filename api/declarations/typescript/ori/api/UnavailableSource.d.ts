import { type BaboonGeneratedLatest } from '../../BaboonSharedRuntime';
import { BaboonBinReader, BaboonBinWriter, BaboonCodecContext, Lazy } from '../../BaboonSharedRuntime';
export declare class UnavailableSource implements BaboonGeneratedLatest {
    private readonly _sourceId;
    private readonly _state;
    private readonly _label;
    private readonly _location;
    constructor(sourceId: bigint, state: string, label: string, location: string);
    get sourceId(): bigint;
    get state(): string;
    get label(): string;
    get location(): string;
    toJSON(): Record<string, unknown>;
    with(overrides: {
        sourceId?: bigint;
        state?: string;
        label?: string;
        location?: string;
    }): UnavailableSource;
    static fromPlain(obj: {
        sourceId: bigint;
        state: string;
        label: string;
        location: string;
    }): UnavailableSource;
    static readonly BaboonDomainVersion = "1.0.0";
    baboonDomainVersion(): string;
    static readonly BaboonDomainIdentifier = "ori.api";
    baboonDomainIdentifier(): string;
    static readonly BaboonTypeIdentifier = "ori.api/:#UnavailableSource";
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
    static jsonCodec(): UnavailableSource_JsonCodec;
    static binCodec(): UnavailableSource_UEBACodec;
}
export declare class UnavailableSource_JsonCodec {
    encode(ctx: BaboonCodecContext, value: UnavailableSource): unknown;
    decode(ctx: BaboonCodecContext, json: unknown): UnavailableSource;
    static readonly BaboonDomainVersion = "1.0.0";
    baboonDomainVersion(): string;
    static readonly BaboonDomainIdentifier = "ori.api";
    baboonDomainIdentifier(): string;
    static readonly BaboonTypeIdentifier = "ori.api/:#UnavailableSource";
    baboonTypeIdentifier(): string;
    static lazyInstance: Lazy<UnavailableSource_JsonCodec>;
    static get instance(): UnavailableSource_JsonCodec;
}
export declare class UnavailableSource_UEBACodec {
    encode(ctx: BaboonCodecContext, value: UnavailableSource, writer: BaboonBinWriter): void;
    decode(ctx: BaboonCodecContext, reader: BaboonBinReader): UnavailableSource;
    static readonly BaboonDomainVersion = "1.0.0";
    baboonDomainVersion(): string;
    static readonly BaboonDomainIdentifier = "ori.api";
    baboonDomainIdentifier(): string;
    static readonly BaboonTypeIdentifier = "ori.api/:#UnavailableSource";
    baboonTypeIdentifier(): string;
    static lazyInstance: Lazy<UnavailableSource_UEBACodec>;
    static get instance(): UnavailableSource_UEBACodec;
}
