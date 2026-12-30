import { type BaboonGeneratedLatest } from '../../../../BaboonSharedRuntime';
import { BaboonBinReader, BaboonBinWriter, BaboonCodecContext, Lazy } from '../../../../BaboonSharedRuntime';
import { Author } from '../../Author';
export declare class In implements BaboonGeneratedLatest {
    private readonly _assignment;
    private readonly _author;
    private readonly _ifRevision;
    private readonly _key;
    private readonly _project;
    private readonly _requestKey;
    private readonly _task;
    private readonly _ifFlowStartEvent;
    constructor(assignment: string, author: Author, ifRevision: bigint | undefined, key: string, project: string, requestKey: string | undefined, task: string, ifFlowStartEvent: string | undefined);
    get assignment(): string;
    get author(): Author;
    get ifRevision(): bigint | undefined;
    get key(): string;
    get project(): string;
    get requestKey(): string | undefined;
    get task(): string;
    get ifFlowStartEvent(): string | undefined;
    toJSON(): Record<string, unknown>;
    with(overrides: {
        assignment?: string;
        author?: Author;
        ifRevision?: bigint | undefined;
        key?: string;
        project?: string;
        requestKey?: string | undefined;
        task?: string;
        ifFlowStartEvent?: string | undefined;
    }): In;
    static fromPlain(obj: {
        assignment: string;
        author: Author;
        ifRevision: bigint | undefined;
        key: string;
        project: string;
        requestKey: string | undefined;
        task: string;
        ifFlowStartEvent: string | undefined;
    }): In;
    static readonly BaboonDomainVersion = "1.0.0";
    baboonDomainVersion(): string;
    static readonly BaboonDomainIdentifier = "ori.api";
    baboonDomainIdentifier(): string;
    static readonly BaboonTypeIdentifier = "ori.api/FlowService/flowPassReserve#in";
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
    static jsonCodec(): In_JsonCodec;
    static binCodec(): In_UEBACodec;
}
export declare class In_JsonCodec {
    encode(ctx: BaboonCodecContext, value: In): unknown;
    decode(ctx: BaboonCodecContext, json: unknown): In;
    static readonly BaboonDomainVersion = "1.0.0";
    baboonDomainVersion(): string;
    static readonly BaboonDomainIdentifier = "ori.api";
    baboonDomainIdentifier(): string;
    static readonly BaboonTypeIdentifier = "ori.api/FlowService/flowPassReserve#in";
    baboonTypeIdentifier(): string;
    static lazyInstance: Lazy<In_JsonCodec>;
    static get instance(): In_JsonCodec;
}
export declare class In_UEBACodec {
    encode(ctx: BaboonCodecContext, value: In, writer: BaboonBinWriter): void;
    decode(ctx: BaboonCodecContext, reader: BaboonBinReader): In;
    static readonly BaboonDomainVersion = "1.0.0";
    baboonDomainVersion(): string;
    static readonly BaboonDomainIdentifier = "ori.api";
    baboonDomainIdentifier(): string;
    static readonly BaboonTypeIdentifier = "ori.api/FlowService/flowPassReserve#in";
    baboonTypeIdentifier(): string;
    static lazyInstance: Lazy<In_UEBACodec>;
    static get instance(): In_UEBACodec;
}
