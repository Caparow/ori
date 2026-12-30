import { type BaboonGeneratedLatest } from '../../../../BaboonSharedRuntime';
import { BaboonBinReader, BaboonBinWriter, BaboonCodecContext, Lazy } from '../../../../BaboonSharedRuntime';
import { Author } from '../../Author';
import { TextChange } from '../../TextChange';
export declare class In implements BaboonGeneratedLatest {
    private readonly _assignment;
    private readonly _author;
    private readonly _cap;
    private readonly _deadline;
    private readonly _ifBudgetRevision;
    private readonly _ifFlowRevision;
    private readonly _ifTaskRevision;
    private readonly _key;
    private readonly _project;
    private readonly _requestKey;
    private readonly _task;
    private readonly _used;
    constructor(assignment: string, author: Author, cap: bigint | undefined, deadline: TextChange | undefined, ifBudgetRevision: bigint | undefined, ifFlowRevision: bigint | undefined, ifTaskRevision: bigint | undefined, key: string, project: string, requestKey: string | undefined, task: string, used: bigint);
    get assignment(): string;
    get author(): Author;
    get cap(): bigint | undefined;
    get deadline(): TextChange | undefined;
    get ifBudgetRevision(): bigint | undefined;
    get ifFlowRevision(): bigint | undefined;
    get ifTaskRevision(): bigint | undefined;
    get key(): string;
    get project(): string;
    get requestKey(): string | undefined;
    get task(): string;
    get used(): bigint;
    toJSON(): Record<string, unknown>;
    with(overrides: {
        assignment?: string;
        author?: Author;
        cap?: bigint | undefined;
        deadline?: TextChange | undefined;
        ifBudgetRevision?: bigint | undefined;
        ifFlowRevision?: bigint | undefined;
        ifTaskRevision?: bigint | undefined;
        key?: string;
        project?: string;
        requestKey?: string | undefined;
        task?: string;
        used?: bigint;
    }): In;
    static fromPlain(obj: {
        assignment: string;
        author: Author;
        cap: bigint | undefined;
        deadline: TextChange | undefined;
        ifBudgetRevision: bigint | undefined;
        ifFlowRevision: bigint | undefined;
        ifTaskRevision: bigint | undefined;
        key: string;
        project: string;
        requestKey: string | undefined;
        task: string;
        used: bigint;
    }): In;
    static readonly BaboonDomainVersion = "1.0.0";
    baboonDomainVersion(): string;
    static readonly BaboonDomainIdentifier = "ori.api";
    baboonDomainIdentifier(): string;
    static readonly BaboonTypeIdentifier = "ori.api/FlowService/flowStartPass#in";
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
    static readonly BaboonTypeIdentifier = "ori.api/FlowService/flowStartPass#in";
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
    static readonly BaboonTypeIdentifier = "ori.api/FlowService/flowStartPass#in";
    baboonTypeIdentifier(): string;
    static lazyInstance: Lazy<In_UEBACodec>;
    static get instance(): In_UEBACodec;
}
