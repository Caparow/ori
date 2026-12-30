import { type BaboonGeneratedLatest } from '../../BaboonSharedRuntime';
import { BaboonBinReader, BaboonBinWriter, BaboonCodecContext, Lazy } from '../../BaboonSharedRuntime';
export declare class ContextFinding implements BaboonGeneratedLatest {
    private readonly _id;
    private readonly _revision;
    private readonly _title;
    private readonly _titleTruncated;
    private readonly _affected;
    private readonly _findingKind;
    private readonly _status;
    private readonly _findingStatus;
    private readonly _severity;
    private readonly _blocking;
    constructor(id: string, revision: bigint, title: string, titleTruncated: boolean, affected: string, findingKind: string, status: string, findingStatus: string | undefined, severity: string | undefined, blocking: boolean | undefined);
    get id(): string;
    get revision(): bigint;
    get title(): string;
    get titleTruncated(): boolean;
    get affected(): string;
    get findingKind(): string;
    get status(): string;
    get findingStatus(): string | undefined;
    get severity(): string | undefined;
    get blocking(): boolean | undefined;
    toJSON(): Record<string, unknown>;
    with(overrides: {
        id?: string;
        revision?: bigint;
        title?: string;
        titleTruncated?: boolean;
        affected?: string;
        findingKind?: string;
        status?: string;
        findingStatus?: string | undefined;
        severity?: string | undefined;
        blocking?: boolean | undefined;
    }): ContextFinding;
    static fromPlain(obj: {
        id: string;
        revision: bigint;
        title: string;
        titleTruncated: boolean;
        affected: string;
        findingKind: string;
        status: string;
        findingStatus: string | undefined;
        severity: string | undefined;
        blocking: boolean | undefined;
    }): ContextFinding;
    static readonly BaboonDomainVersion = "1.0.0";
    baboonDomainVersion(): string;
    static readonly BaboonDomainIdentifier = "ori.api";
    baboonDomainIdentifier(): string;
    static readonly BaboonTypeIdentifier = "ori.api/:#ContextFinding";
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
    static jsonCodec(): ContextFinding_JsonCodec;
    static binCodec(): ContextFinding_UEBACodec;
}
export declare class ContextFinding_JsonCodec {
    encode(ctx: BaboonCodecContext, value: ContextFinding): unknown;
    decode(ctx: BaboonCodecContext, json: unknown): ContextFinding;
    static readonly BaboonDomainVersion = "1.0.0";
    baboonDomainVersion(): string;
    static readonly BaboonDomainIdentifier = "ori.api";
    baboonDomainIdentifier(): string;
    static readonly BaboonTypeIdentifier = "ori.api/:#ContextFinding";
    baboonTypeIdentifier(): string;
    static lazyInstance: Lazy<ContextFinding_JsonCodec>;
    static get instance(): ContextFinding_JsonCodec;
}
export declare class ContextFinding_UEBACodec {
    encode(ctx: BaboonCodecContext, value: ContextFinding, writer: BaboonBinWriter): void;
    decode(ctx: BaboonCodecContext, reader: BaboonBinReader): ContextFinding;
    static readonly BaboonDomainVersion = "1.0.0";
    baboonDomainVersion(): string;
    static readonly BaboonDomainIdentifier = "ori.api";
    baboonDomainIdentifier(): string;
    static readonly BaboonTypeIdentifier = "ori.api/:#ContextFinding";
    baboonTypeIdentifier(): string;
    static lazyInstance: Lazy<ContextFinding_UEBACodec>;
    static get instance(): ContextFinding_UEBACodec;
}
