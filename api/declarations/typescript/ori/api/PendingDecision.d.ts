import { type BaboonGeneratedLatest } from '../../BaboonSharedRuntime';
import { BaboonBinReader, BaboonBinWriter, BaboonCodecContext, Lazy } from '../../BaboonSharedRuntime';
import { Author } from './Author';
export declare class PendingDecision implements BaboonGeneratedLatest {
    private readonly _id;
    private readonly _title;
    private readonly _asker;
    private readonly _createdAt;
    constructor(id: string, title: string, asker: Author | undefined, createdAt: string | undefined);
    get id(): string;
    get title(): string;
    get asker(): Author | undefined;
    get createdAt(): string | undefined;
    toJSON(): Record<string, unknown>;
    with(overrides: {
        id?: string;
        title?: string;
        asker?: Author | undefined;
        createdAt?: string | undefined;
    }): PendingDecision;
    static fromPlain(obj: {
        id: string;
        title: string;
        asker: Author | undefined;
        createdAt: string | undefined;
    }): PendingDecision;
    static readonly BaboonDomainVersion = "1.0.0";
    baboonDomainVersion(): string;
    static readonly BaboonDomainIdentifier = "ori.api";
    baboonDomainIdentifier(): string;
    static readonly BaboonTypeIdentifier = "ori.api/:#PendingDecision";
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
    static jsonCodec(): PendingDecision_JsonCodec;
    static binCodec(): PendingDecision_UEBACodec;
}
export declare class PendingDecision_JsonCodec {
    encode(ctx: BaboonCodecContext, value: PendingDecision): unknown;
    decode(ctx: BaboonCodecContext, json: unknown): PendingDecision;
    static readonly BaboonDomainVersion = "1.0.0";
    baboonDomainVersion(): string;
    static readonly BaboonDomainIdentifier = "ori.api";
    baboonDomainIdentifier(): string;
    static readonly BaboonTypeIdentifier = "ori.api/:#PendingDecision";
    baboonTypeIdentifier(): string;
    static lazyInstance: Lazy<PendingDecision_JsonCodec>;
    static get instance(): PendingDecision_JsonCodec;
}
export declare class PendingDecision_UEBACodec {
    encode(ctx: BaboonCodecContext, value: PendingDecision, writer: BaboonBinWriter): void;
    decode(ctx: BaboonCodecContext, reader: BaboonBinReader): PendingDecision;
    static readonly BaboonDomainVersion = "1.0.0";
    baboonDomainVersion(): string;
    static readonly BaboonDomainIdentifier = "ori.api";
    baboonDomainIdentifier(): string;
    static readonly BaboonTypeIdentifier = "ori.api/:#PendingDecision";
    baboonTypeIdentifier(): string;
    static lazyInstance: Lazy<PendingDecision_UEBACodec>;
    static get instance(): PendingDecision_UEBACodec;
}
