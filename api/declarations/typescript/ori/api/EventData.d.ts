import { type BaboonAdtMemberMeta, type BaboonGeneratedLatest } from '../../BaboonSharedRuntime';
import { BaboonBinReader, BaboonBinWriter, BaboonCodecContext, Lazy } from '../../BaboonSharedRuntime';
import { ArtifactChange } from './ArtifactChange';
import { PreviousFlow } from './PreviousFlow';
import { TaskLink } from './TaskLink';
import { TaskPatch } from './TaskPatch';
export type EventData = EventData_Creation | EventData_Update | EventData_Transition | EventData_Note | EventData_Log | EventData_Decision | EventData_Archive | EventData_Movement | EventData_Relation | EventData_File | EventData_FlowChange | EventData_Retirement | EventData_Adoption | EventData_Pass;
export declare const EventData: {
    readonly BaboonDomainVersion: '1.0.0';
    readonly BaboonDomainIdentifier: 'ori.api';
    readonly BaboonTypeIdentifier: 'ori.api/:#EventData';
    readonly BaboonSameInVersions: readonly ["1.0.0"];
    readonly BaboonForwardReadable: {
        readonly [version: string]: string;
    };
    readonly BaboonMinReaderVersions: {
        readonly [tier: string]: string;
    };
    readonly BaboonAdtTypeIdentifier: 'ori.api/:#EventData';
    readonly jsonCodec: () => EventData_JsonCodec;
    readonly binCodec: () => EventData_UEBACodec;
};
export declare class EventData_Creation implements BaboonAdtMemberMeta, BaboonGeneratedLatest {
    readonly $type: 'ori.api/[ori.api/:#EventData]#Creation';
    private readonly _tags;
    private readonly _question;
    private readonly _desc;
    private readonly _parent;
    private readonly _options;
    private readonly _patch;
    constructor(tags: Array<string> | undefined, question: string | undefined, desc: string | undefined, parent: string | undefined, options: Array<string> | undefined, patch: TaskPatch | undefined);
    get tags(): Array<string> | undefined;
    get question(): string | undefined;
    get desc(): string | undefined;
    get parent(): string | undefined;
    get options(): Array<string> | undefined;
    get patch(): TaskPatch | undefined;
    toJSON(): Record<string, unknown>;
    with(overrides: {
        tags?: Array<string> | undefined;
        question?: string | undefined;
        desc?: string | undefined;
        parent?: string | undefined;
        options?: Array<string> | undefined;
        patch?: TaskPatch | undefined;
    }): EventData_Creation;
    static fromPlain(obj: {
        tags: Array<string> | undefined;
        question: string | undefined;
        desc: string | undefined;
        parent: string | undefined;
        options: Array<string> | undefined;
        patch: TaskPatch | undefined;
    }): EventData_Creation;
    static readonly BaboonDomainVersion = "1.0.0";
    baboonDomainVersion(): string;
    static readonly BaboonDomainIdentifier = "ori.api";
    baboonDomainIdentifier(): string;
    static readonly BaboonTypeIdentifier = "ori.api/[ori.api/:#EventData]#Creation";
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
    static readonly BaboonAdtTypeIdentifier = "ori.api/:#EventData";
    baboonAdtTypeIdentifier(): string;
    static jsonCodec(): EventData_Creation_JsonCodec;
    static binCodec(): EventData_Creation_UEBACodec;
}
export declare class EventData_Creation_JsonCodec {
    encode(ctx: BaboonCodecContext, value: EventData_Creation): unknown;
    decode(ctx: BaboonCodecContext, json: unknown): EventData_Creation;
    static readonly BaboonDomainVersion = "1.0.0";
    baboonDomainVersion(): string;
    static readonly BaboonDomainIdentifier = "ori.api";
    baboonDomainIdentifier(): string;
    static readonly BaboonTypeIdentifier = "ori.api/[ori.api/:#EventData]#Creation";
    baboonTypeIdentifier(): string;
    static readonly BaboonAdtTypeIdentifier = "ori.api/:#EventData";
    baboonAdtTypeIdentifier(): string;
    static lazyInstance: Lazy<EventData_Creation_JsonCodec>;
    static get instance(): EventData_Creation_JsonCodec;
}
export declare class EventData_Creation_UEBACodec {
    encode(ctx: BaboonCodecContext, value: EventData_Creation, writer: BaboonBinWriter): void;
    decode(ctx: BaboonCodecContext, reader: BaboonBinReader): EventData_Creation;
    static readonly BaboonDomainVersion = "1.0.0";
    baboonDomainVersion(): string;
    static readonly BaboonDomainIdentifier = "ori.api";
    baboonDomainIdentifier(): string;
    static readonly BaboonTypeIdentifier = "ori.api/[ori.api/:#EventData]#Creation";
    baboonTypeIdentifier(): string;
    static readonly BaboonAdtTypeIdentifier = "ori.api/:#EventData";
    baboonAdtTypeIdentifier(): string;
    static lazyInstance: Lazy<EventData_Creation_UEBACodec>;
    static get instance(): EventData_Creation_UEBACodec;
}
export declare class EventData_Update implements BaboonAdtMemberMeta, BaboonGeneratedLatest {
    readonly $type: 'ori.api/[ori.api/:#EventData]#Update';
    private readonly _patch;
    private readonly _tagsAdded;
    private readonly _tagsRemoved;
    constructor(patch: TaskPatch, tagsAdded: Array<string> | undefined, tagsRemoved: Array<string> | undefined);
    get patch(): TaskPatch;
    get tagsAdded(): Array<string> | undefined;
    get tagsRemoved(): Array<string> | undefined;
    toJSON(): Record<string, unknown>;
    with(overrides: {
        patch?: TaskPatch;
        tagsAdded?: Array<string> | undefined;
        tagsRemoved?: Array<string> | undefined;
    }): EventData_Update;
    static fromPlain(obj: {
        patch: TaskPatch;
        tagsAdded: Array<string> | undefined;
        tagsRemoved: Array<string> | undefined;
    }): EventData_Update;
    static readonly BaboonDomainVersion = "1.0.0";
    baboonDomainVersion(): string;
    static readonly BaboonDomainIdentifier = "ori.api";
    baboonDomainIdentifier(): string;
    static readonly BaboonTypeIdentifier = "ori.api/[ori.api/:#EventData]#Update";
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
    static readonly BaboonAdtTypeIdentifier = "ori.api/:#EventData";
    baboonAdtTypeIdentifier(): string;
    static jsonCodec(): EventData_Update_JsonCodec;
    static binCodec(): EventData_Update_UEBACodec;
}
export declare class EventData_Update_JsonCodec {
    encode(ctx: BaboonCodecContext, value: EventData_Update): unknown;
    decode(ctx: BaboonCodecContext, json: unknown): EventData_Update;
    static readonly BaboonDomainVersion = "1.0.0";
    baboonDomainVersion(): string;
    static readonly BaboonDomainIdentifier = "ori.api";
    baboonDomainIdentifier(): string;
    static readonly BaboonTypeIdentifier = "ori.api/[ori.api/:#EventData]#Update";
    baboonTypeIdentifier(): string;
    static readonly BaboonAdtTypeIdentifier = "ori.api/:#EventData";
    baboonAdtTypeIdentifier(): string;
    static lazyInstance: Lazy<EventData_Update_JsonCodec>;
    static get instance(): EventData_Update_JsonCodec;
}
export declare class EventData_Update_UEBACodec {
    encode(ctx: BaboonCodecContext, value: EventData_Update, writer: BaboonBinWriter): void;
    decode(ctx: BaboonCodecContext, reader: BaboonBinReader): EventData_Update;
    static readonly BaboonDomainVersion = "1.0.0";
    baboonDomainVersion(): string;
    static readonly BaboonDomainIdentifier = "ori.api";
    baboonDomainIdentifier(): string;
    static readonly BaboonTypeIdentifier = "ori.api/[ori.api/:#EventData]#Update";
    baboonTypeIdentifier(): string;
    static readonly BaboonAdtTypeIdentifier = "ori.api/:#EventData";
    baboonAdtTypeIdentifier(): string;
    static lazyInstance: Lazy<EventData_Update_UEBACodec>;
    static get instance(): EventData_Update_UEBACodec;
}
export declare class EventData_Transition implements BaboonAdtMemberMeta, BaboonGeneratedLatest {
    readonly $type: 'ori.api/[ori.api/:#EventData]#Transition';
    private readonly _patch;
    private readonly _tagsAdded;
    private readonly _tagsRemoved;
    constructor(patch: TaskPatch | undefined, tagsAdded: Array<string> | undefined, tagsRemoved: Array<string> | undefined);
    get patch(): TaskPatch | undefined;
    get tagsAdded(): Array<string> | undefined;
    get tagsRemoved(): Array<string> | undefined;
    toJSON(): Record<string, unknown>;
    with(overrides: {
        patch?: TaskPatch | undefined;
        tagsAdded?: Array<string> | undefined;
        tagsRemoved?: Array<string> | undefined;
    }): EventData_Transition;
    static fromPlain(obj: {
        patch: TaskPatch | undefined;
        tagsAdded: Array<string> | undefined;
        tagsRemoved: Array<string> | undefined;
    }): EventData_Transition;
    static readonly BaboonDomainVersion = "1.0.0";
    baboonDomainVersion(): string;
    static readonly BaboonDomainIdentifier = "ori.api";
    baboonDomainIdentifier(): string;
    static readonly BaboonTypeIdentifier = "ori.api/[ori.api/:#EventData]#Transition";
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
    static readonly BaboonAdtTypeIdentifier = "ori.api/:#EventData";
    baboonAdtTypeIdentifier(): string;
    static jsonCodec(): EventData_Transition_JsonCodec;
    static binCodec(): EventData_Transition_UEBACodec;
}
export declare class EventData_Transition_JsonCodec {
    encode(ctx: BaboonCodecContext, value: EventData_Transition): unknown;
    decode(ctx: BaboonCodecContext, json: unknown): EventData_Transition;
    static readonly BaboonDomainVersion = "1.0.0";
    baboonDomainVersion(): string;
    static readonly BaboonDomainIdentifier = "ori.api";
    baboonDomainIdentifier(): string;
    static readonly BaboonTypeIdentifier = "ori.api/[ori.api/:#EventData]#Transition";
    baboonTypeIdentifier(): string;
    static readonly BaboonAdtTypeIdentifier = "ori.api/:#EventData";
    baboonAdtTypeIdentifier(): string;
    static lazyInstance: Lazy<EventData_Transition_JsonCodec>;
    static get instance(): EventData_Transition_JsonCodec;
}
export declare class EventData_Transition_UEBACodec {
    encode(ctx: BaboonCodecContext, value: EventData_Transition, writer: BaboonBinWriter): void;
    decode(ctx: BaboonCodecContext, reader: BaboonBinReader): EventData_Transition;
    static readonly BaboonDomainVersion = "1.0.0";
    baboonDomainVersion(): string;
    static readonly BaboonDomainIdentifier = "ori.api";
    baboonDomainIdentifier(): string;
    static readonly BaboonTypeIdentifier = "ori.api/[ori.api/:#EventData]#Transition";
    baboonTypeIdentifier(): string;
    static readonly BaboonAdtTypeIdentifier = "ori.api/:#EventData";
    baboonAdtTypeIdentifier(): string;
    static lazyInstance: Lazy<EventData_Transition_UEBACodec>;
    static get instance(): EventData_Transition_UEBACodec;
}
export declare class EventData_Note implements BaboonAdtMemberMeta, BaboonGeneratedLatest {
    readonly $type: 'ori.api/[ori.api/:#EventData]#Note';
    private readonly _text;
    constructor(text: string);
    get text(): string;
    toJSON(): Record<string, unknown>;
    with(overrides: {
        text?: string;
    }): EventData_Note;
    static fromPlain(obj: {
        text: string;
    }): EventData_Note;
    static readonly BaboonDomainVersion = "1.0.0";
    baboonDomainVersion(): string;
    static readonly BaboonDomainIdentifier = "ori.api";
    baboonDomainIdentifier(): string;
    static readonly BaboonTypeIdentifier = "ori.api/[ori.api/:#EventData]#Note";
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
    static readonly BaboonAdtTypeIdentifier = "ori.api/:#EventData";
    baboonAdtTypeIdentifier(): string;
    static jsonCodec(): EventData_Note_JsonCodec;
    static binCodec(): EventData_Note_UEBACodec;
}
export declare class EventData_Note_JsonCodec {
    encode(ctx: BaboonCodecContext, value: EventData_Note): unknown;
    decode(ctx: BaboonCodecContext, json: unknown): EventData_Note;
    static readonly BaboonDomainVersion = "1.0.0";
    baboonDomainVersion(): string;
    static readonly BaboonDomainIdentifier = "ori.api";
    baboonDomainIdentifier(): string;
    static readonly BaboonTypeIdentifier = "ori.api/[ori.api/:#EventData]#Note";
    baboonTypeIdentifier(): string;
    static readonly BaboonAdtTypeIdentifier = "ori.api/:#EventData";
    baboonAdtTypeIdentifier(): string;
    static lazyInstance: Lazy<EventData_Note_JsonCodec>;
    static get instance(): EventData_Note_JsonCodec;
}
export declare class EventData_Note_UEBACodec {
    encode(ctx: BaboonCodecContext, value: EventData_Note, writer: BaboonBinWriter): void;
    decode(ctx: BaboonCodecContext, reader: BaboonBinReader): EventData_Note;
    static readonly BaboonDomainVersion = "1.0.0";
    baboonDomainVersion(): string;
    static readonly BaboonDomainIdentifier = "ori.api";
    baboonDomainIdentifier(): string;
    static readonly BaboonTypeIdentifier = "ori.api/[ori.api/:#EventData]#Note";
    baboonTypeIdentifier(): string;
    static readonly BaboonAdtTypeIdentifier = "ori.api/:#EventData";
    baboonAdtTypeIdentifier(): string;
    static lazyInstance: Lazy<EventData_Note_UEBACodec>;
    static get instance(): EventData_Note_UEBACodec;
}
export declare class EventData_Log implements BaboonAdtMemberMeta, BaboonGeneratedLatest {
    readonly $type: 'ori.api/[ori.api/:#EventData]#Log';
    private readonly _text;
    constructor(text: string);
    get text(): string;
    toJSON(): Record<string, unknown>;
    with(overrides: {
        text?: string;
    }): EventData_Log;
    static fromPlain(obj: {
        text: string;
    }): EventData_Log;
    static readonly BaboonDomainVersion = "1.0.0";
    baboonDomainVersion(): string;
    static readonly BaboonDomainIdentifier = "ori.api";
    baboonDomainIdentifier(): string;
    static readonly BaboonTypeIdentifier = "ori.api/[ori.api/:#EventData]#Log";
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
    static readonly BaboonAdtTypeIdentifier = "ori.api/:#EventData";
    baboonAdtTypeIdentifier(): string;
    static jsonCodec(): EventData_Log_JsonCodec;
    static binCodec(): EventData_Log_UEBACodec;
}
export declare class EventData_Log_JsonCodec {
    encode(ctx: BaboonCodecContext, value: EventData_Log): unknown;
    decode(ctx: BaboonCodecContext, json: unknown): EventData_Log;
    static readonly BaboonDomainVersion = "1.0.0";
    baboonDomainVersion(): string;
    static readonly BaboonDomainIdentifier = "ori.api";
    baboonDomainIdentifier(): string;
    static readonly BaboonTypeIdentifier = "ori.api/[ori.api/:#EventData]#Log";
    baboonTypeIdentifier(): string;
    static readonly BaboonAdtTypeIdentifier = "ori.api/:#EventData";
    baboonAdtTypeIdentifier(): string;
    static lazyInstance: Lazy<EventData_Log_JsonCodec>;
    static get instance(): EventData_Log_JsonCodec;
}
export declare class EventData_Log_UEBACodec {
    encode(ctx: BaboonCodecContext, value: EventData_Log, writer: BaboonBinWriter): void;
    decode(ctx: BaboonCodecContext, reader: BaboonBinReader): EventData_Log;
    static readonly BaboonDomainVersion = "1.0.0";
    baboonDomainVersion(): string;
    static readonly BaboonDomainIdentifier = "ori.api";
    baboonDomainIdentifier(): string;
    static readonly BaboonTypeIdentifier = "ori.api/[ori.api/:#EventData]#Log";
    baboonTypeIdentifier(): string;
    static readonly BaboonAdtTypeIdentifier = "ori.api/:#EventData";
    baboonAdtTypeIdentifier(): string;
    static lazyInstance: Lazy<EventData_Log_UEBACodec>;
    static get instance(): EventData_Log_UEBACodec;
}
export declare class EventData_Decision implements BaboonAdtMemberMeta, BaboonGeneratedLatest {
    readonly $type: 'ori.api/[ori.api/:#EventData]#Decision';
    private readonly _question;
    private readonly _answer;
    private readonly _option;
    constructor(question: string, answer: string | undefined, option: bigint | undefined);
    get question(): string;
    get answer(): string | undefined;
    get option(): bigint | undefined;
    toJSON(): Record<string, unknown>;
    with(overrides: {
        question?: string;
        answer?: string | undefined;
        option?: bigint | undefined;
    }): EventData_Decision;
    static fromPlain(obj: {
        question: string;
        answer: string | undefined;
        option: bigint | undefined;
    }): EventData_Decision;
    static readonly BaboonDomainVersion = "1.0.0";
    baboonDomainVersion(): string;
    static readonly BaboonDomainIdentifier = "ori.api";
    baboonDomainIdentifier(): string;
    static readonly BaboonTypeIdentifier = "ori.api/[ori.api/:#EventData]#Decision";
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
    static readonly BaboonAdtTypeIdentifier = "ori.api/:#EventData";
    baboonAdtTypeIdentifier(): string;
    static jsonCodec(): EventData_Decision_JsonCodec;
    static binCodec(): EventData_Decision_UEBACodec;
}
export declare class EventData_Decision_JsonCodec {
    encode(ctx: BaboonCodecContext, value: EventData_Decision): unknown;
    decode(ctx: BaboonCodecContext, json: unknown): EventData_Decision;
    static readonly BaboonDomainVersion = "1.0.0";
    baboonDomainVersion(): string;
    static readonly BaboonDomainIdentifier = "ori.api";
    baboonDomainIdentifier(): string;
    static readonly BaboonTypeIdentifier = "ori.api/[ori.api/:#EventData]#Decision";
    baboonTypeIdentifier(): string;
    static readonly BaboonAdtTypeIdentifier = "ori.api/:#EventData";
    baboonAdtTypeIdentifier(): string;
    static lazyInstance: Lazy<EventData_Decision_JsonCodec>;
    static get instance(): EventData_Decision_JsonCodec;
}
export declare class EventData_Decision_UEBACodec {
    encode(ctx: BaboonCodecContext, value: EventData_Decision, writer: BaboonBinWriter): void;
    decode(ctx: BaboonCodecContext, reader: BaboonBinReader): EventData_Decision;
    static readonly BaboonDomainVersion = "1.0.0";
    baboonDomainVersion(): string;
    static readonly BaboonDomainIdentifier = "ori.api";
    baboonDomainIdentifier(): string;
    static readonly BaboonTypeIdentifier = "ori.api/[ori.api/:#EventData]#Decision";
    baboonTypeIdentifier(): string;
    static readonly BaboonAdtTypeIdentifier = "ori.api/:#EventData";
    baboonAdtTypeIdentifier(): string;
    static lazyInstance: Lazy<EventData_Decision_UEBACodec>;
    static get instance(): EventData_Decision_UEBACodec;
}
export declare class EventData_Archive implements BaboonAdtMemberMeta, BaboonGeneratedLatest {
    readonly $type: 'ori.api/[ori.api/:#EventData]#Archive';
    private readonly _root;
    private readonly _disposition;
    constructor(root: string | undefined, disposition: string | undefined);
    get root(): string | undefined;
    get disposition(): string | undefined;
    toJSON(): Record<string, unknown>;
    with(overrides: {
        root?: string | undefined;
        disposition?: string | undefined;
    }): EventData_Archive;
    static fromPlain(obj: {
        root: string | undefined;
        disposition: string | undefined;
    }): EventData_Archive;
    static readonly BaboonDomainVersion = "1.0.0";
    baboonDomainVersion(): string;
    static readonly BaboonDomainIdentifier = "ori.api";
    baboonDomainIdentifier(): string;
    static readonly BaboonTypeIdentifier = "ori.api/[ori.api/:#EventData]#Archive";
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
    static readonly BaboonAdtTypeIdentifier = "ori.api/:#EventData";
    baboonAdtTypeIdentifier(): string;
    static jsonCodec(): EventData_Archive_JsonCodec;
    static binCodec(): EventData_Archive_UEBACodec;
}
export declare class EventData_Archive_JsonCodec {
    encode(ctx: BaboonCodecContext, value: EventData_Archive): unknown;
    decode(ctx: BaboonCodecContext, json: unknown): EventData_Archive;
    static readonly BaboonDomainVersion = "1.0.0";
    baboonDomainVersion(): string;
    static readonly BaboonDomainIdentifier = "ori.api";
    baboonDomainIdentifier(): string;
    static readonly BaboonTypeIdentifier = "ori.api/[ori.api/:#EventData]#Archive";
    baboonTypeIdentifier(): string;
    static readonly BaboonAdtTypeIdentifier = "ori.api/:#EventData";
    baboonAdtTypeIdentifier(): string;
    static lazyInstance: Lazy<EventData_Archive_JsonCodec>;
    static get instance(): EventData_Archive_JsonCodec;
}
export declare class EventData_Archive_UEBACodec {
    encode(ctx: BaboonCodecContext, value: EventData_Archive, writer: BaboonBinWriter): void;
    decode(ctx: BaboonCodecContext, reader: BaboonBinReader): EventData_Archive;
    static readonly BaboonDomainVersion = "1.0.0";
    baboonDomainVersion(): string;
    static readonly BaboonDomainIdentifier = "ori.api";
    baboonDomainIdentifier(): string;
    static readonly BaboonTypeIdentifier = "ori.api/[ori.api/:#EventData]#Archive";
    baboonTypeIdentifier(): string;
    static readonly BaboonAdtTypeIdentifier = "ori.api/:#EventData";
    baboonAdtTypeIdentifier(): string;
    static lazyInstance: Lazy<EventData_Archive_UEBACodec>;
    static get instance(): EventData_Archive_UEBACodec;
}
export declare class EventData_Movement implements BaboonAdtMemberMeta, BaboonGeneratedLatest {
    readonly $type: 'ori.api/[ori.api/:#EventData]#Movement';
    private readonly _id;
    private readonly _sourceProject;
    private readonly _sourceId;
    private readonly _destinationProject;
    private readonly _destinationId;
    private readonly _sourceParent;
    private readonly _destinationParent;
    constructor(id: string | undefined, sourceProject: string | undefined, sourceId: string | undefined, destinationProject: string | undefined, destinationId: string | undefined, sourceParent: string | undefined, destinationParent: string | undefined);
    get id(): string | undefined;
    get sourceProject(): string | undefined;
    get sourceId(): string | undefined;
    get destinationProject(): string | undefined;
    get destinationId(): string | undefined;
    get sourceParent(): string | undefined;
    get destinationParent(): string | undefined;
    toJSON(): Record<string, unknown>;
    with(overrides: {
        id?: string | undefined;
        sourceProject?: string | undefined;
        sourceId?: string | undefined;
        destinationProject?: string | undefined;
        destinationId?: string | undefined;
        sourceParent?: string | undefined;
        destinationParent?: string | undefined;
    }): EventData_Movement;
    static fromPlain(obj: {
        id: string | undefined;
        sourceProject: string | undefined;
        sourceId: string | undefined;
        destinationProject: string | undefined;
        destinationId: string | undefined;
        sourceParent: string | undefined;
        destinationParent: string | undefined;
    }): EventData_Movement;
    static readonly BaboonDomainVersion = "1.0.0";
    baboonDomainVersion(): string;
    static readonly BaboonDomainIdentifier = "ori.api";
    baboonDomainIdentifier(): string;
    static readonly BaboonTypeIdentifier = "ori.api/[ori.api/:#EventData]#Movement";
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
    static readonly BaboonAdtTypeIdentifier = "ori.api/:#EventData";
    baboonAdtTypeIdentifier(): string;
    static jsonCodec(): EventData_Movement_JsonCodec;
    static binCodec(): EventData_Movement_UEBACodec;
}
export declare class EventData_Movement_JsonCodec {
    encode(ctx: BaboonCodecContext, value: EventData_Movement): unknown;
    decode(ctx: BaboonCodecContext, json: unknown): EventData_Movement;
    static readonly BaboonDomainVersion = "1.0.0";
    baboonDomainVersion(): string;
    static readonly BaboonDomainIdentifier = "ori.api";
    baboonDomainIdentifier(): string;
    static readonly BaboonTypeIdentifier = "ori.api/[ori.api/:#EventData]#Movement";
    baboonTypeIdentifier(): string;
    static readonly BaboonAdtTypeIdentifier = "ori.api/:#EventData";
    baboonAdtTypeIdentifier(): string;
    static lazyInstance: Lazy<EventData_Movement_JsonCodec>;
    static get instance(): EventData_Movement_JsonCodec;
}
export declare class EventData_Movement_UEBACodec {
    encode(ctx: BaboonCodecContext, value: EventData_Movement, writer: BaboonBinWriter): void;
    decode(ctx: BaboonCodecContext, reader: BaboonBinReader): EventData_Movement;
    static readonly BaboonDomainVersion = "1.0.0";
    baboonDomainVersion(): string;
    static readonly BaboonDomainIdentifier = "ori.api";
    baboonDomainIdentifier(): string;
    static readonly BaboonTypeIdentifier = "ori.api/[ori.api/:#EventData]#Movement";
    baboonTypeIdentifier(): string;
    static readonly BaboonAdtTypeIdentifier = "ori.api/:#EventData";
    baboonAdtTypeIdentifier(): string;
    static lazyInstance: Lazy<EventData_Movement_UEBACodec>;
    static get instance(): EventData_Movement_UEBACodec;
}
export declare class EventData_Relation implements BaboonAdtMemberMeta, BaboonGeneratedLatest {
    readonly $type: 'ori.api/[ori.api/:#EventData]#Relation';
    private readonly _link;
    constructor(link: TaskLink);
    get link(): TaskLink;
    toJSON(): Record<string, unknown>;
    with(overrides: {
        link?: TaskLink;
    }): EventData_Relation;
    static fromPlain(obj: {
        link: TaskLink;
    }): EventData_Relation;
    static readonly BaboonDomainVersion = "1.0.0";
    baboonDomainVersion(): string;
    static readonly BaboonDomainIdentifier = "ori.api";
    baboonDomainIdentifier(): string;
    static readonly BaboonTypeIdentifier = "ori.api/[ori.api/:#EventData]#Relation";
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
    static readonly BaboonAdtTypeIdentifier = "ori.api/:#EventData";
    baboonAdtTypeIdentifier(): string;
    static jsonCodec(): EventData_Relation_JsonCodec;
    static binCodec(): EventData_Relation_UEBACodec;
}
export declare class EventData_Relation_JsonCodec {
    encode(ctx: BaboonCodecContext, value: EventData_Relation): unknown;
    decode(ctx: BaboonCodecContext, json: unknown): EventData_Relation;
    static readonly BaboonDomainVersion = "1.0.0";
    baboonDomainVersion(): string;
    static readonly BaboonDomainIdentifier = "ori.api";
    baboonDomainIdentifier(): string;
    static readonly BaboonTypeIdentifier = "ori.api/[ori.api/:#EventData]#Relation";
    baboonTypeIdentifier(): string;
    static readonly BaboonAdtTypeIdentifier = "ori.api/:#EventData";
    baboonAdtTypeIdentifier(): string;
    static lazyInstance: Lazy<EventData_Relation_JsonCodec>;
    static get instance(): EventData_Relation_JsonCodec;
}
export declare class EventData_Relation_UEBACodec {
    encode(ctx: BaboonCodecContext, value: EventData_Relation, writer: BaboonBinWriter): void;
    decode(ctx: BaboonCodecContext, reader: BaboonBinReader): EventData_Relation;
    static readonly BaboonDomainVersion = "1.0.0";
    baboonDomainVersion(): string;
    static readonly BaboonDomainIdentifier = "ori.api";
    baboonDomainIdentifier(): string;
    static readonly BaboonTypeIdentifier = "ori.api/[ori.api/:#EventData]#Relation";
    baboonTypeIdentifier(): string;
    static readonly BaboonAdtTypeIdentifier = "ori.api/:#EventData";
    baboonAdtTypeIdentifier(): string;
    static lazyInstance: Lazy<EventData_Relation_UEBACodec>;
    static get instance(): EventData_Relation_UEBACodec;
}
export declare class EventData_File implements BaboonAdtMemberMeta, BaboonGeneratedLatest {
    readonly $type: 'ori.api/[ori.api/:#EventData]#File';
    private readonly _artifactChange;
    constructor(artifactChange: ArtifactChange);
    get artifactChange(): ArtifactChange;
    toJSON(): Record<string, unknown>;
    with(overrides: {
        artifactChange?: ArtifactChange;
    }): EventData_File;
    static fromPlain(obj: {
        artifactChange: ArtifactChange;
    }): EventData_File;
    static readonly BaboonDomainVersion = "1.0.0";
    baboonDomainVersion(): string;
    static readonly BaboonDomainIdentifier = "ori.api";
    baboonDomainIdentifier(): string;
    static readonly BaboonTypeIdentifier = "ori.api/[ori.api/:#EventData]#File";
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
    static readonly BaboonAdtTypeIdentifier = "ori.api/:#EventData";
    baboonAdtTypeIdentifier(): string;
    static jsonCodec(): EventData_File_JsonCodec;
    static binCodec(): EventData_File_UEBACodec;
}
export declare class EventData_File_JsonCodec {
    encode(ctx: BaboonCodecContext, value: EventData_File): unknown;
    decode(ctx: BaboonCodecContext, json: unknown): EventData_File;
    static readonly BaboonDomainVersion = "1.0.0";
    baboonDomainVersion(): string;
    static readonly BaboonDomainIdentifier = "ori.api";
    baboonDomainIdentifier(): string;
    static readonly BaboonTypeIdentifier = "ori.api/[ori.api/:#EventData]#File";
    baboonTypeIdentifier(): string;
    static readonly BaboonAdtTypeIdentifier = "ori.api/:#EventData";
    baboonAdtTypeIdentifier(): string;
    static lazyInstance: Lazy<EventData_File_JsonCodec>;
    static get instance(): EventData_File_JsonCodec;
}
export declare class EventData_File_UEBACodec {
    encode(ctx: BaboonCodecContext, value: EventData_File, writer: BaboonBinWriter): void;
    decode(ctx: BaboonCodecContext, reader: BaboonBinReader): EventData_File;
    static readonly BaboonDomainVersion = "1.0.0";
    baboonDomainVersion(): string;
    static readonly BaboonDomainIdentifier = "ori.api";
    baboonDomainIdentifier(): string;
    static readonly BaboonTypeIdentifier = "ori.api/[ori.api/:#EventData]#File";
    baboonTypeIdentifier(): string;
    static readonly BaboonAdtTypeIdentifier = "ori.api/:#EventData";
    baboonAdtTypeIdentifier(): string;
    static lazyInstance: Lazy<EventData_File_UEBACodec>;
    static get instance(): EventData_File_UEBACodec;
}
export declare class EventData_FlowChange implements BaboonAdtMemberMeta, BaboonGeneratedLatest {
    readonly $type: 'ori.api/[ori.api/:#EventData]#FlowChange';
    private readonly _instance;
    private readonly _previousState;
    private readonly _state;
    private readonly _previous;
    private readonly _result;
    private readonly _checkpoint;
    private readonly _outcome;
    private readonly _waitKey;
    constructor(instance: bigint | undefined, previousState: string | undefined, state: string | undefined, previous: PreviousFlow | undefined, result: string | undefined, checkpoint: string | undefined, outcome: string | undefined, waitKey: string | undefined);
    get instance(): bigint | undefined;
    get previousState(): string | undefined;
    get state(): string | undefined;
    get previous(): PreviousFlow | undefined;
    get result(): string | undefined;
    get checkpoint(): string | undefined;
    get outcome(): string | undefined;
    get waitKey(): string | undefined;
    toJSON(): Record<string, unknown>;
    with(overrides: {
        instance?: bigint | undefined;
        previousState?: string | undefined;
        state?: string | undefined;
        previous?: PreviousFlow | undefined;
        result?: string | undefined;
        checkpoint?: string | undefined;
        outcome?: string | undefined;
        waitKey?: string | undefined;
    }): EventData_FlowChange;
    static fromPlain(obj: {
        instance: bigint | undefined;
        previousState: string | undefined;
        state: string | undefined;
        previous: PreviousFlow | undefined;
        result: string | undefined;
        checkpoint: string | undefined;
        outcome: string | undefined;
        waitKey: string | undefined;
    }): EventData_FlowChange;
    static readonly BaboonDomainVersion = "1.0.0";
    baboonDomainVersion(): string;
    static readonly BaboonDomainIdentifier = "ori.api";
    baboonDomainIdentifier(): string;
    static readonly BaboonTypeIdentifier = "ori.api/[ori.api/:#EventData]#FlowChange";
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
    static readonly BaboonAdtTypeIdentifier = "ori.api/:#EventData";
    baboonAdtTypeIdentifier(): string;
    static jsonCodec(): EventData_FlowChange_JsonCodec;
    static binCodec(): EventData_FlowChange_UEBACodec;
}
export declare class EventData_FlowChange_JsonCodec {
    encode(ctx: BaboonCodecContext, value: EventData_FlowChange): unknown;
    decode(ctx: BaboonCodecContext, json: unknown): EventData_FlowChange;
    static readonly BaboonDomainVersion = "1.0.0";
    baboonDomainVersion(): string;
    static readonly BaboonDomainIdentifier = "ori.api";
    baboonDomainIdentifier(): string;
    static readonly BaboonTypeIdentifier = "ori.api/[ori.api/:#EventData]#FlowChange";
    baboonTypeIdentifier(): string;
    static readonly BaboonAdtTypeIdentifier = "ori.api/:#EventData";
    baboonAdtTypeIdentifier(): string;
    static lazyInstance: Lazy<EventData_FlowChange_JsonCodec>;
    static get instance(): EventData_FlowChange_JsonCodec;
}
export declare class EventData_FlowChange_UEBACodec {
    encode(ctx: BaboonCodecContext, value: EventData_FlowChange, writer: BaboonBinWriter): void;
    decode(ctx: BaboonCodecContext, reader: BaboonBinReader): EventData_FlowChange;
    static readonly BaboonDomainVersion = "1.0.0";
    baboonDomainVersion(): string;
    static readonly BaboonDomainIdentifier = "ori.api";
    baboonDomainIdentifier(): string;
    static readonly BaboonTypeIdentifier = "ori.api/[ori.api/:#EventData]#FlowChange";
    baboonTypeIdentifier(): string;
    static readonly BaboonAdtTypeIdentifier = "ori.api/:#EventData";
    baboonAdtTypeIdentifier(): string;
    static lazyInstance: Lazy<EventData_FlowChange_UEBACodec>;
    static get instance(): EventData_FlowChange_UEBACodec;
}
export declare class EventData_Retirement implements BaboonAdtMemberMeta, BaboonGeneratedLatest {
    readonly $type: 'ori.api/[ori.api/:#EventData]#Retirement';
    private readonly _retiredInstance;
    private readonly _root;
    constructor(retiredInstance: bigint, root: string);
    get retiredInstance(): bigint;
    get root(): string;
    toJSON(): Record<string, unknown>;
    with(overrides: {
        retiredInstance?: bigint;
        root?: string;
    }): EventData_Retirement;
    static fromPlain(obj: {
        retiredInstance: bigint;
        root: string;
    }): EventData_Retirement;
    static readonly BaboonDomainVersion = "1.0.0";
    baboonDomainVersion(): string;
    static readonly BaboonDomainIdentifier = "ori.api";
    baboonDomainIdentifier(): string;
    static readonly BaboonTypeIdentifier = "ori.api/[ori.api/:#EventData]#Retirement";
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
    static readonly BaboonAdtTypeIdentifier = "ori.api/:#EventData";
    baboonAdtTypeIdentifier(): string;
    static jsonCodec(): EventData_Retirement_JsonCodec;
    static binCodec(): EventData_Retirement_UEBACodec;
}
export declare class EventData_Retirement_JsonCodec {
    encode(ctx: BaboonCodecContext, value: EventData_Retirement): unknown;
    decode(ctx: BaboonCodecContext, json: unknown): EventData_Retirement;
    static readonly BaboonDomainVersion = "1.0.0";
    baboonDomainVersion(): string;
    static readonly BaboonDomainIdentifier = "ori.api";
    baboonDomainIdentifier(): string;
    static readonly BaboonTypeIdentifier = "ori.api/[ori.api/:#EventData]#Retirement";
    baboonTypeIdentifier(): string;
    static readonly BaboonAdtTypeIdentifier = "ori.api/:#EventData";
    baboonAdtTypeIdentifier(): string;
    static lazyInstance: Lazy<EventData_Retirement_JsonCodec>;
    static get instance(): EventData_Retirement_JsonCodec;
}
export declare class EventData_Retirement_UEBACodec {
    encode(ctx: BaboonCodecContext, value: EventData_Retirement, writer: BaboonBinWriter): void;
    decode(ctx: BaboonCodecContext, reader: BaboonBinReader): EventData_Retirement;
    static readonly BaboonDomainVersion = "1.0.0";
    baboonDomainVersion(): string;
    static readonly BaboonDomainIdentifier = "ori.api";
    baboonDomainIdentifier(): string;
    static readonly BaboonTypeIdentifier = "ori.api/[ori.api/:#EventData]#Retirement";
    baboonTypeIdentifier(): string;
    static readonly BaboonAdtTypeIdentifier = "ori.api/:#EventData";
    baboonAdtTypeIdentifier(): string;
    static lazyInstance: Lazy<EventData_Retirement_UEBACodec>;
    static get instance(): EventData_Retirement_UEBACodec;
}
export declare class EventData_Adoption implements BaboonAdtMemberMeta, BaboonGeneratedLatest {
    readonly $type: 'ori.api/[ori.api/:#EventData]#Adoption';
    private readonly _adopted;
    private readonly _cap;
    private readonly _deadline;
    constructor(adopted: bigint, cap: bigint | undefined, deadline: string | undefined);
    get adopted(): bigint;
    get cap(): bigint | undefined;
    get deadline(): string | undefined;
    toJSON(): Record<string, unknown>;
    with(overrides: {
        adopted?: bigint;
        cap?: bigint | undefined;
        deadline?: string | undefined;
    }): EventData_Adoption;
    static fromPlain(obj: {
        adopted: bigint;
        cap: bigint | undefined;
        deadline: string | undefined;
    }): EventData_Adoption;
    static readonly BaboonDomainVersion = "1.0.0";
    baboonDomainVersion(): string;
    static readonly BaboonDomainIdentifier = "ori.api";
    baboonDomainIdentifier(): string;
    static readonly BaboonTypeIdentifier = "ori.api/[ori.api/:#EventData]#Adoption";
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
    static readonly BaboonAdtTypeIdentifier = "ori.api/:#EventData";
    baboonAdtTypeIdentifier(): string;
    static jsonCodec(): EventData_Adoption_JsonCodec;
    static binCodec(): EventData_Adoption_UEBACodec;
}
export declare class EventData_Adoption_JsonCodec {
    encode(ctx: BaboonCodecContext, value: EventData_Adoption): unknown;
    decode(ctx: BaboonCodecContext, json: unknown): EventData_Adoption;
    static readonly BaboonDomainVersion = "1.0.0";
    baboonDomainVersion(): string;
    static readonly BaboonDomainIdentifier = "ori.api";
    baboonDomainIdentifier(): string;
    static readonly BaboonTypeIdentifier = "ori.api/[ori.api/:#EventData]#Adoption";
    baboonTypeIdentifier(): string;
    static readonly BaboonAdtTypeIdentifier = "ori.api/:#EventData";
    baboonAdtTypeIdentifier(): string;
    static lazyInstance: Lazy<EventData_Adoption_JsonCodec>;
    static get instance(): EventData_Adoption_JsonCodec;
}
export declare class EventData_Adoption_UEBACodec {
    encode(ctx: BaboonCodecContext, value: EventData_Adoption, writer: BaboonBinWriter): void;
    decode(ctx: BaboonCodecContext, reader: BaboonBinReader): EventData_Adoption;
    static readonly BaboonDomainVersion = "1.0.0";
    baboonDomainVersion(): string;
    static readonly BaboonDomainIdentifier = "ori.api";
    baboonDomainIdentifier(): string;
    static readonly BaboonTypeIdentifier = "ori.api/[ori.api/:#EventData]#Adoption";
    baboonTypeIdentifier(): string;
    static readonly BaboonAdtTypeIdentifier = "ori.api/:#EventData";
    baboonAdtTypeIdentifier(): string;
    static lazyInstance: Lazy<EventData_Adoption_UEBACodec>;
    static get instance(): EventData_Adoption_UEBACodec;
}
export declare class EventData_Pass implements BaboonAdtMemberMeta, BaboonGeneratedLatest {
    readonly $type: 'ori.api/[ori.api/:#EventData]#Pass';
    private readonly _key;
    private readonly _round;
    private readonly _assignment;
    private readonly _outcome;
    constructor(key: string, round: bigint, assignment: string, outcome: string | undefined);
    get key(): string;
    get round(): bigint;
    get assignment(): string;
    get outcome(): string | undefined;
    toJSON(): Record<string, unknown>;
    with(overrides: {
        key?: string;
        round?: bigint;
        assignment?: string;
        outcome?: string | undefined;
    }): EventData_Pass;
    static fromPlain(obj: {
        key: string;
        round: bigint;
        assignment: string;
        outcome: string | undefined;
    }): EventData_Pass;
    static readonly BaboonDomainVersion = "1.0.0";
    baboonDomainVersion(): string;
    static readonly BaboonDomainIdentifier = "ori.api";
    baboonDomainIdentifier(): string;
    static readonly BaboonTypeIdentifier = "ori.api/[ori.api/:#EventData]#Pass";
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
    static readonly BaboonAdtTypeIdentifier = "ori.api/:#EventData";
    baboonAdtTypeIdentifier(): string;
    static jsonCodec(): EventData_Pass_JsonCodec;
    static binCodec(): EventData_Pass_UEBACodec;
}
export declare class EventData_Pass_JsonCodec {
    encode(ctx: BaboonCodecContext, value: EventData_Pass): unknown;
    decode(ctx: BaboonCodecContext, json: unknown): EventData_Pass;
    static readonly BaboonDomainVersion = "1.0.0";
    baboonDomainVersion(): string;
    static readonly BaboonDomainIdentifier = "ori.api";
    baboonDomainIdentifier(): string;
    static readonly BaboonTypeIdentifier = "ori.api/[ori.api/:#EventData]#Pass";
    baboonTypeIdentifier(): string;
    static readonly BaboonAdtTypeIdentifier = "ori.api/:#EventData";
    baboonAdtTypeIdentifier(): string;
    static lazyInstance: Lazy<EventData_Pass_JsonCodec>;
    static get instance(): EventData_Pass_JsonCodec;
}
export declare class EventData_Pass_UEBACodec {
    encode(ctx: BaboonCodecContext, value: EventData_Pass, writer: BaboonBinWriter): void;
    decode(ctx: BaboonCodecContext, reader: BaboonBinReader): EventData_Pass;
    static readonly BaboonDomainVersion = "1.0.0";
    baboonDomainVersion(): string;
    static readonly BaboonDomainIdentifier = "ori.api";
    baboonDomainIdentifier(): string;
    static readonly BaboonTypeIdentifier = "ori.api/[ori.api/:#EventData]#Pass";
    baboonTypeIdentifier(): string;
    static readonly BaboonAdtTypeIdentifier = "ori.api/:#EventData";
    baboonAdtTypeIdentifier(): string;
    static lazyInstance: Lazy<EventData_Pass_UEBACodec>;
    static get instance(): EventData_Pass_UEBACodec;
}
export declare class EventData_JsonCodec {
    encode(ctx: BaboonCodecContext, value: EventData): unknown;
    decode(ctx: BaboonCodecContext, json: unknown): EventData;
    static readonly BaboonDomainVersion = "1.0.0";
    baboonDomainVersion(): string;
    static readonly BaboonDomainIdentifier = "ori.api";
    baboonDomainIdentifier(): string;
    static readonly BaboonTypeIdentifier = "ori.api/:#EventData";
    baboonTypeIdentifier(): string;
    static readonly BaboonAdtTypeIdentifier = "ori.api/:#EventData";
    baboonAdtTypeIdentifier(): string;
    static lazyInstance: Lazy<EventData_JsonCodec>;
    static get instance(): EventData_JsonCodec;
}
export declare class EventData_UEBACodec {
    encode(ctx: BaboonCodecContext, value: EventData, writer: BaboonBinWriter): void;
    decode(ctx: BaboonCodecContext, reader: BaboonBinReader): EventData;
    static readonly BaboonDomainVersion = "1.0.0";
    baboonDomainVersion(): string;
    static readonly BaboonDomainIdentifier = "ori.api";
    baboonDomainIdentifier(): string;
    static readonly BaboonTypeIdentifier = "ori.api/:#EventData";
    baboonTypeIdentifier(): string;
    static readonly BaboonAdtTypeIdentifier = "ori.api/:#EventData";
    baboonAdtTypeIdentifier(): string;
    static lazyInstance: Lazy<EventData_UEBACodec>;
    static get instance(): EventData_UEBACodec;
}
