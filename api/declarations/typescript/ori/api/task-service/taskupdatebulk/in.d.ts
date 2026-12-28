import { type BaboonGeneratedLatest } from '../../../../BaboonSharedRuntime';
import { BaboonBinReader, BaboonBinWriter, BaboonCodecContext, Lazy } from '../../../../BaboonSharedRuntime';
import { Author } from '../../Author';
import { TaskTarget } from '../../TaskTarget';
import { TextChange } from '../../TextChange';
export declare class In implements BaboonGeneratedLatest {
    private readonly _addTags;
    private readonly _assignee;
    private readonly _author;
    private readonly _disposition;
    private readonly _items;
    private readonly _project;
    private readonly _reason;
    private readonly _removeTags;
    private readonly _requestKey;
    private readonly _status;
    constructor(addTags: Array<string> | undefined, assignee: TextChange | undefined, author: Author, disposition: string | undefined, items: Array<TaskTarget>, project: string, reason: string | undefined, removeTags: Array<string> | undefined, requestKey: string | undefined, status: string | undefined);
    get addTags(): Array<string> | undefined;
    get assignee(): TextChange | undefined;
    get author(): Author;
    get disposition(): string | undefined;
    get items(): Array<TaskTarget>;
    get project(): string;
    get reason(): string | undefined;
    get removeTags(): Array<string> | undefined;
    get requestKey(): string | undefined;
    get status(): string | undefined;
    toJSON(): Record<string, unknown>;
    with(overrides: {
        addTags?: Array<string> | undefined;
        assignee?: TextChange | undefined;
        author?: Author;
        disposition?: string | undefined;
        items?: Array<TaskTarget>;
        project?: string;
        reason?: string | undefined;
        removeTags?: Array<string> | undefined;
        requestKey?: string | undefined;
        status?: string | undefined;
    }): In;
    static fromPlain(obj: {
        addTags: Array<string> | undefined;
        assignee: TextChange | undefined;
        author: Author;
        disposition: string | undefined;
        items: Array<TaskTarget>;
        project: string;
        reason: string | undefined;
        removeTags: Array<string> | undefined;
        requestKey: string | undefined;
        status: string | undefined;
    }): In;
    static readonly BaboonDomainVersion = "1.0.0";
    baboonDomainVersion(): string;
    static readonly BaboonDomainIdentifier = "ori.api";
    baboonDomainIdentifier(): string;
    static readonly BaboonTypeIdentifier = "ori.api/TaskService/taskUpdateBulk#in";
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
    static readonly BaboonTypeIdentifier = "ori.api/TaskService/taskUpdateBulk#in";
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
    static readonly BaboonTypeIdentifier = "ori.api/TaskService/taskUpdateBulk#in";
    baboonTypeIdentifier(): string;
    static lazyInstance: Lazy<In_UEBACodec>;
    static get instance(): In_UEBACodec;
}
