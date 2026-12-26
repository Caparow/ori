import { type BaboonGeneratedLatest } from '../../BaboonSharedRuntime';
import { BaboonBinReader, BaboonBinWriter, BaboonCodecContext, Lazy } from '../../BaboonSharedRuntime';
export declare class MoreAttention implements BaboonGeneratedLatest {
    private readonly _decisionsOpen;
    private readonly _blocked;
    private readonly _inProgress;
    private readonly _needsInput;
    private readonly _reviews;
    constructor(decisionsOpen: boolean, blocked: boolean, inProgress: boolean, needsInput: boolean, reviews: boolean);
    get decisionsOpen(): boolean;
    get blocked(): boolean;
    get inProgress(): boolean;
    get needsInput(): boolean;
    get reviews(): boolean;
    toJSON(): Record<string, unknown>;
    with(overrides: {
        decisionsOpen?: boolean;
        blocked?: boolean;
        inProgress?: boolean;
        needsInput?: boolean;
        reviews?: boolean;
    }): MoreAttention;
    static fromPlain(obj: {
        decisionsOpen: boolean;
        blocked: boolean;
        inProgress: boolean;
        needsInput: boolean;
        reviews: boolean;
    }): MoreAttention;
    static readonly BaboonDomainVersion = "1.0.0";
    baboonDomainVersion(): string;
    static readonly BaboonDomainIdentifier = "ori.api";
    baboonDomainIdentifier(): string;
    static readonly BaboonTypeIdentifier = "ori.api/:#MoreAttention";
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
    static jsonCodec(): MoreAttention_JsonCodec;
    static binCodec(): MoreAttention_UEBACodec;
}
export declare class MoreAttention_JsonCodec {
    encode(ctx: BaboonCodecContext, value: MoreAttention): unknown;
    decode(ctx: BaboonCodecContext, json: unknown): MoreAttention;
    static readonly BaboonDomainVersion = "1.0.0";
    baboonDomainVersion(): string;
    static readonly BaboonDomainIdentifier = "ori.api";
    baboonDomainIdentifier(): string;
    static readonly BaboonTypeIdentifier = "ori.api/:#MoreAttention";
    baboonTypeIdentifier(): string;
    static lazyInstance: Lazy<MoreAttention_JsonCodec>;
    static get instance(): MoreAttention_JsonCodec;
}
export declare class MoreAttention_UEBACodec {
    encode(ctx: BaboonCodecContext, value: MoreAttention, writer: BaboonBinWriter): void;
    decode(ctx: BaboonCodecContext, reader: BaboonBinReader): MoreAttention;
    static readonly BaboonDomainVersion = "1.0.0";
    baboonDomainVersion(): string;
    static readonly BaboonDomainIdentifier = "ori.api";
    baboonDomainIdentifier(): string;
    static readonly BaboonTypeIdentifier = "ori.api/:#MoreAttention";
    baboonTypeIdentifier(): string;
    static lazyInstance: Lazy<MoreAttention_UEBACodec>;
    static get instance(): MoreAttention_UEBACodec;
}
