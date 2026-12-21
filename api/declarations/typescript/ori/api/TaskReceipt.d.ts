import { type BaboonGeneratedLatest } from '../../BaboonSharedRuntime';
import { BaboonBinReader, BaboonBinWriter, BaboonCodecContext, Lazy } from '../../BaboonSharedRuntime';
import { Author } from './Author';
export declare class TaskReceipt implements BaboonGeneratedLatest {
    private readonly _project;
    private readonly _id;
    private readonly _parent;
    private readonly _type;
    private readonly _title;
    private readonly _status;
    private readonly _revision;
    private readonly _archived;
    private readonly _disposition;
    private readonly _resolution;
    private readonly _answer;
    private readonly _chosenOption;
    private readonly _answerer;
    constructor(project: string, id: string, parent: string | undefined, type_: string, title: string, status: string, revision: bigint, archived: boolean, disposition: string | undefined, resolution: string | undefined, answer: string | undefined, chosenOption: bigint | undefined, answerer: Author | undefined);
    get project(): string;
    get id(): string;
    get parent(): string | undefined;
    get type_(): string;
    get title(): string;
    get status(): string;
    get revision(): bigint;
    get archived(): boolean;
    get disposition(): string | undefined;
    get resolution(): string | undefined;
    get answer(): string | undefined;
    get chosenOption(): bigint | undefined;
    get answerer(): Author | undefined;
    toJSON(): Record<string, unknown>;
    with(overrides: {
        project?: string;
        id?: string;
        parent?: string | undefined;
        type?: string;
        title?: string;
        status?: string;
        revision?: bigint;
        archived?: boolean;
        disposition?: string | undefined;
        resolution?: string | undefined;
        answer?: string | undefined;
        chosenOption?: bigint | undefined;
        answerer?: Author | undefined;
    }): TaskReceipt;
    static fromPlain(obj: {
        project: string;
        id: string;
        parent: string | undefined;
        type: string;
        title: string;
        status: string;
        revision: bigint;
        archived: boolean;
        disposition: string | undefined;
        resolution: string | undefined;
        answer: string | undefined;
        chosenOption: bigint | undefined;
        answerer: Author | undefined;
    }): TaskReceipt;
    static readonly BaboonDomainVersion = "1.0.0";
    baboonDomainVersion(): string;
    static readonly BaboonDomainIdentifier = "ori.api";
    baboonDomainIdentifier(): string;
    static readonly BaboonTypeIdentifier = "ori.api/:#TaskReceipt";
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
    static jsonCodec(): TaskReceipt_JsonCodec;
    static binCodec(): TaskReceipt_UEBACodec;
}
export declare class TaskReceipt_JsonCodec {
    encode(ctx: BaboonCodecContext, value: TaskReceipt): unknown;
    decode(ctx: BaboonCodecContext, json: unknown): TaskReceipt;
    static readonly BaboonDomainVersion = "1.0.0";
    baboonDomainVersion(): string;
    static readonly BaboonDomainIdentifier = "ori.api";
    baboonDomainIdentifier(): string;
    static readonly BaboonTypeIdentifier = "ori.api/:#TaskReceipt";
    baboonTypeIdentifier(): string;
    static lazyInstance: Lazy<TaskReceipt_JsonCodec>;
    static get instance(): TaskReceipt_JsonCodec;
}
export declare class TaskReceipt_UEBACodec {
    encode(ctx: BaboonCodecContext, value: TaskReceipt, writer: BaboonBinWriter): void;
    decode(ctx: BaboonCodecContext, reader: BaboonBinReader): TaskReceipt;
    static readonly BaboonDomainVersion = "1.0.0";
    baboonDomainVersion(): string;
    static readonly BaboonDomainIdentifier = "ori.api";
    baboonDomainIdentifier(): string;
    static readonly BaboonTypeIdentifier = "ori.api/:#TaskReceipt";
    baboonTypeIdentifier(): string;
    static lazyInstance: Lazy<TaskReceipt_UEBACodec>;
    static get instance(): TaskReceipt_UEBACodec;
}
