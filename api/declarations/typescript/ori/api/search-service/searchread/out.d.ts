import { type BaboonGeneratedLatest } from '../../../../BaboonSharedRuntime';
import { BaboonBinReader, BaboonBinWriter, BaboonCodecContext, Lazy } from '../../../../BaboonSharedRuntime';
export declare class Out implements BaboonGeneratedLatest {
    private readonly _project;
    private readonly _sourceId;
    private readonly _sourceFamily;
    private readonly _sourceKind;
    private readonly _taskId;
    private readonly _label;
    private readonly _location;
    private readonly _revision;
    private readonly _digest;
    private readonly _offset;
    private readonly _nextOffset;
    private readonly _totalBytes;
    private readonly _text;
    constructor(project: string, sourceId: bigint, sourceFamily: string, sourceKind: string, taskId: string | undefined, label: string, location: string, revision: string, digest: string, offset: bigint, nextOffset: bigint | undefined, totalBytes: bigint, text: string);
    get project(): string;
    get sourceId(): bigint;
    get sourceFamily(): string;
    get sourceKind(): string;
    get taskId(): string | undefined;
    get label(): string;
    get location(): string;
    get revision(): string;
    get digest(): string;
    get offset(): bigint;
    get nextOffset(): bigint | undefined;
    get totalBytes(): bigint;
    get text(): string;
    toJSON(): Record<string, unknown>;
    with(overrides: {
        project?: string;
        sourceId?: bigint;
        sourceFamily?: string;
        sourceKind?: string;
        taskId?: string | undefined;
        label?: string;
        location?: string;
        revision?: string;
        digest?: string;
        offset?: bigint;
        nextOffset?: bigint | undefined;
        totalBytes?: bigint;
        text?: string;
    }): Out;
    static fromPlain(obj: {
        project: string;
        sourceId: bigint;
        sourceFamily: string;
        sourceKind: string;
        taskId: string | undefined;
        label: string;
        location: string;
        revision: string;
        digest: string;
        offset: bigint;
        nextOffset: bigint | undefined;
        totalBytes: bigint;
        text: string;
    }): Out;
    static readonly BaboonDomainVersion = "1.0.0";
    baboonDomainVersion(): string;
    static readonly BaboonDomainIdentifier = "ori.api";
    baboonDomainIdentifier(): string;
    static readonly BaboonTypeIdentifier = "ori.api/SearchService/searchRead#out";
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
    static jsonCodec(): Out_JsonCodec;
    static binCodec(): Out_UEBACodec;
}
export declare class Out_JsonCodec {
    encode(ctx: BaboonCodecContext, value: Out): unknown;
    decode(ctx: BaboonCodecContext, json: unknown): Out;
    static readonly BaboonDomainVersion = "1.0.0";
    baboonDomainVersion(): string;
    static readonly BaboonDomainIdentifier = "ori.api";
    baboonDomainIdentifier(): string;
    static readonly BaboonTypeIdentifier = "ori.api/SearchService/searchRead#out";
    baboonTypeIdentifier(): string;
    static lazyInstance: Lazy<Out_JsonCodec>;
    static get instance(): Out_JsonCodec;
}
export declare class Out_UEBACodec {
    encode(ctx: BaboonCodecContext, value: Out, writer: BaboonBinWriter): void;
    decode(ctx: BaboonCodecContext, reader: BaboonBinReader): Out;
    static readonly BaboonDomainVersion = "1.0.0";
    baboonDomainVersion(): string;
    static readonly BaboonDomainIdentifier = "ori.api";
    baboonDomainIdentifier(): string;
    static readonly BaboonTypeIdentifier = "ori.api/SearchService/searchRead#out";
    baboonTypeIdentifier(): string;
    static lazyInstance: Lazy<Out_UEBACodec>;
    static get instance(): Out_UEBACodec;
}
