import { type BaboonGeneratedLatest } from '../../BaboonSharedRuntime';
import { BaboonBinReader, BaboonBinWriter, BaboonCodecContext, Lazy } from '../../BaboonSharedRuntime';
export declare class ContextPass implements BaboonGeneratedLatest {
    private readonly _round;
    private readonly _key;
    private readonly _keyTruncated;
    private readonly _assignment;
    private readonly _assignmentTruncated;
    constructor(round: bigint, key: string, keyTruncated: boolean, assignment: string, assignmentTruncated: boolean);
    get round(): bigint;
    get key(): string;
    get keyTruncated(): boolean;
    get assignment(): string;
    get assignmentTruncated(): boolean;
    toJSON(): Record<string, unknown>;
    with(overrides: {
        round?: bigint;
        key?: string;
        keyTruncated?: boolean;
        assignment?: string;
        assignmentTruncated?: boolean;
    }): ContextPass;
    static fromPlain(obj: {
        round: bigint;
        key: string;
        keyTruncated: boolean;
        assignment: string;
        assignmentTruncated: boolean;
    }): ContextPass;
    static readonly BaboonDomainVersion = "1.0.0";
    baboonDomainVersion(): string;
    static readonly BaboonDomainIdentifier = "ori.api";
    baboonDomainIdentifier(): string;
    static readonly BaboonTypeIdentifier = "ori.api/:#ContextPass";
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
    static jsonCodec(): ContextPass_JsonCodec;
    static binCodec(): ContextPass_UEBACodec;
}
export declare class ContextPass_JsonCodec {
    encode(ctx: BaboonCodecContext, value: ContextPass): unknown;
    decode(ctx: BaboonCodecContext, json: unknown): ContextPass;
    static readonly BaboonDomainVersion = "1.0.0";
    baboonDomainVersion(): string;
    static readonly BaboonDomainIdentifier = "ori.api";
    baboonDomainIdentifier(): string;
    static readonly BaboonTypeIdentifier = "ori.api/:#ContextPass";
    baboonTypeIdentifier(): string;
    static lazyInstance: Lazy<ContextPass_JsonCodec>;
    static get instance(): ContextPass_JsonCodec;
}
export declare class ContextPass_UEBACodec {
    encode(ctx: BaboonCodecContext, value: ContextPass, writer: BaboonBinWriter): void;
    decode(ctx: BaboonCodecContext, reader: BaboonBinReader): ContextPass;
    static readonly BaboonDomainVersion = "1.0.0";
    baboonDomainVersion(): string;
    static readonly BaboonDomainIdentifier = "ori.api";
    baboonDomainIdentifier(): string;
    static readonly BaboonTypeIdentifier = "ori.api/:#ContextPass";
    baboonTypeIdentifier(): string;
    static lazyInstance: Lazy<ContextPass_UEBACodec>;
    static get instance(): ContextPass_UEBACodec;
}
