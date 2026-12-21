import { type BaboonGeneratedLatest } from '../../BaboonSharedRuntime';
import { BaboonBinReader, BaboonBinWriter, BaboonCodecContext, Lazy } from '../../BaboonSharedRuntime';
import { Author } from './Author';
export declare class TaskNote implements BaboonGeneratedLatest {
    private readonly _text;
    private readonly _author;
    constructor(text: string, author: Author);
    get text(): string;
    get author(): Author;
    toJSON(): Record<string, unknown>;
    with(overrides: {
        text?: string;
        author?: Author;
    }): TaskNote;
    static fromPlain(obj: {
        text: string;
        author: Author;
    }): TaskNote;
    static readonly BaboonDomainVersion = "1.0.0";
    baboonDomainVersion(): string;
    static readonly BaboonDomainIdentifier = "ori.api";
    baboonDomainIdentifier(): string;
    static readonly BaboonTypeIdentifier = "ori.api/:#TaskNote";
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
    static jsonCodec(): TaskNote_JsonCodec;
    static binCodec(): TaskNote_UEBACodec;
}
export declare class TaskNote_JsonCodec {
    encode(ctx: BaboonCodecContext, value: TaskNote): unknown;
    decode(ctx: BaboonCodecContext, json: unknown): TaskNote;
    static readonly BaboonDomainVersion = "1.0.0";
    baboonDomainVersion(): string;
    static readonly BaboonDomainIdentifier = "ori.api";
    baboonDomainIdentifier(): string;
    static readonly BaboonTypeIdentifier = "ori.api/:#TaskNote";
    baboonTypeIdentifier(): string;
    static lazyInstance: Lazy<TaskNote_JsonCodec>;
    static get instance(): TaskNote_JsonCodec;
}
export declare class TaskNote_UEBACodec {
    encode(ctx: BaboonCodecContext, value: TaskNote, writer: BaboonBinWriter): void;
    decode(ctx: BaboonCodecContext, reader: BaboonBinReader): TaskNote;
    static readonly BaboonDomainVersion = "1.0.0";
    baboonDomainVersion(): string;
    static readonly BaboonDomainIdentifier = "ori.api";
    baboonDomainIdentifier(): string;
    static readonly BaboonTypeIdentifier = "ori.api/:#TaskNote";
    baboonTypeIdentifier(): string;
    static lazyInstance: Lazy<TaskNote_UEBACodec>;
    static get instance(): TaskNote_UEBACodec;
}
