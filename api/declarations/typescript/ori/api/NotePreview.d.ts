import { type BaboonGeneratedLatest } from '../../BaboonSharedRuntime';
import { BaboonBinReader, BaboonBinWriter, BaboonCodecContext, Lazy } from '../../BaboonSharedRuntime';
import { TaskNote } from './TaskNote';
export declare class NotePreview implements BaboonGeneratedLatest {
    private readonly _total;
    private readonly _items;
    constructor(total: bigint, items: Array<TaskNote>);
    get total(): bigint;
    get items(): Array<TaskNote>;
    toJSON(): Record<string, unknown>;
    with(overrides: {
        total?: bigint;
        items?: Array<TaskNote>;
    }): NotePreview;
    static fromPlain(obj: {
        total: bigint;
        items: Array<TaskNote>;
    }): NotePreview;
    static readonly BaboonDomainVersion = "1.0.0";
    baboonDomainVersion(): string;
    static readonly BaboonDomainIdentifier = "ori.api";
    baboonDomainIdentifier(): string;
    static readonly BaboonTypeIdentifier = "ori.api/:#NotePreview";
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
    static jsonCodec(): NotePreview_JsonCodec;
    static binCodec(): NotePreview_UEBACodec;
}
export declare class NotePreview_JsonCodec {
    encode(ctx: BaboonCodecContext, value: NotePreview): unknown;
    decode(ctx: BaboonCodecContext, json: unknown): NotePreview;
    static readonly BaboonDomainVersion = "1.0.0";
    baboonDomainVersion(): string;
    static readonly BaboonDomainIdentifier = "ori.api";
    baboonDomainIdentifier(): string;
    static readonly BaboonTypeIdentifier = "ori.api/:#NotePreview";
    baboonTypeIdentifier(): string;
    static lazyInstance: Lazy<NotePreview_JsonCodec>;
    static get instance(): NotePreview_JsonCodec;
}
export declare class NotePreview_UEBACodec {
    encode(ctx: BaboonCodecContext, value: NotePreview, writer: BaboonBinWriter): void;
    decode(ctx: BaboonCodecContext, reader: BaboonBinReader): NotePreview;
    static readonly BaboonDomainVersion = "1.0.0";
    baboonDomainVersion(): string;
    static readonly BaboonDomainIdentifier = "ori.api";
    baboonDomainIdentifier(): string;
    static readonly BaboonTypeIdentifier = "ori.api/:#NotePreview";
    baboonTypeIdentifier(): string;
    static lazyInstance: Lazy<NotePreview_UEBACodec>;
    static get instance(): NotePreview_UEBACodec;
}
