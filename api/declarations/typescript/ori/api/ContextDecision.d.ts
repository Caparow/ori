import { type BaboonGeneratedLatest } from '../../BaboonSharedRuntime';
import { BaboonBinReader, BaboonBinWriter, BaboonCodecContext, Lazy } from '../../BaboonSharedRuntime';
export declare class ContextDecision implements BaboonGeneratedLatest {
    private readonly _id;
    private readonly _revision;
    private readonly _title;
    private readonly _titleTruncated;
    private readonly _status;
    private readonly _archived;
    private readonly _ancestorHistorical;
    private readonly _resolution;
    private readonly _answer;
    private readonly _answerTruncated;
    constructor(id: string, revision: bigint, title: string, titleTruncated: boolean, status: string, archived: boolean, ancestorHistorical: boolean, resolution: string | undefined, answer: string | undefined, answerTruncated: boolean);
    get id(): string;
    get revision(): bigint;
    get title(): string;
    get titleTruncated(): boolean;
    get status(): string;
    get archived(): boolean;
    get ancestorHistorical(): boolean;
    get resolution(): string | undefined;
    get answer(): string | undefined;
    get answerTruncated(): boolean;
    toJSON(): Record<string, unknown>;
    with(overrides: {
        id?: string;
        revision?: bigint;
        title?: string;
        titleTruncated?: boolean;
        status?: string;
        archived?: boolean;
        ancestorHistorical?: boolean;
        resolution?: string | undefined;
        answer?: string | undefined;
        answerTruncated?: boolean;
    }): ContextDecision;
    static fromPlain(obj: {
        id: string;
        revision: bigint;
        title: string;
        titleTruncated: boolean;
        status: string;
        archived: boolean;
        ancestorHistorical: boolean;
        resolution: string | undefined;
        answer: string | undefined;
        answerTruncated: boolean;
    }): ContextDecision;
    static readonly BaboonDomainVersion = "1.0.0";
    baboonDomainVersion(): string;
    static readonly BaboonDomainIdentifier = "ori.api";
    baboonDomainIdentifier(): string;
    static readonly BaboonTypeIdentifier = "ori.api/:#ContextDecision";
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
    static jsonCodec(): ContextDecision_JsonCodec;
    static binCodec(): ContextDecision_UEBACodec;
}
export declare class ContextDecision_JsonCodec {
    encode(ctx: BaboonCodecContext, value: ContextDecision): unknown;
    decode(ctx: BaboonCodecContext, json: unknown): ContextDecision;
    static readonly BaboonDomainVersion = "1.0.0";
    baboonDomainVersion(): string;
    static readonly BaboonDomainIdentifier = "ori.api";
    baboonDomainIdentifier(): string;
    static readonly BaboonTypeIdentifier = "ori.api/:#ContextDecision";
    baboonTypeIdentifier(): string;
    static lazyInstance: Lazy<ContextDecision_JsonCodec>;
    static get instance(): ContextDecision_JsonCodec;
}
export declare class ContextDecision_UEBACodec {
    encode(ctx: BaboonCodecContext, value: ContextDecision, writer: BaboonBinWriter): void;
    decode(ctx: BaboonCodecContext, reader: BaboonBinReader): ContextDecision;
    static readonly BaboonDomainVersion = "1.0.0";
    baboonDomainVersion(): string;
    static readonly BaboonDomainIdentifier = "ori.api";
    baboonDomainIdentifier(): string;
    static readonly BaboonTypeIdentifier = "ori.api/:#ContextDecision";
    baboonTypeIdentifier(): string;
    static lazyInstance: Lazy<ContextDecision_UEBACodec>;
    static get instance(): ContextDecision_UEBACodec;
}
