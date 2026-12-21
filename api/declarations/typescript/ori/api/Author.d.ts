import { type BaboonGeneratedLatest } from '../../BaboonSharedRuntime';
import { BaboonBinReader, BaboonBinWriter, BaboonCodecContext, Lazy } from '../../BaboonSharedRuntime';
export declare class Author implements BaboonGeneratedLatest {
    private readonly _kind;
    private readonly _agent;
    private readonly _session;
    constructor(kind: string, agent: string | undefined, session: string | undefined);
    get kind(): string;
    get agent(): string | undefined;
    get session(): string | undefined;
    toJSON(): Record<string, unknown>;
    with(overrides: {
        kind?: string;
        agent?: string | undefined;
        session?: string | undefined;
    }): Author;
    static fromPlain(obj: {
        kind: string;
        agent: string | undefined;
        session: string | undefined;
    }): Author;
    static readonly BaboonDomainVersion = "1.0.0";
    baboonDomainVersion(): string;
    static readonly BaboonDomainIdentifier = "ori.api";
    baboonDomainIdentifier(): string;
    static readonly BaboonTypeIdentifier = "ori.api/:#Author";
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
    static jsonCodec(): Author_JsonCodec;
    static binCodec(): Author_UEBACodec;
}
export declare class Author_JsonCodec {
    encode(ctx: BaboonCodecContext, value: Author): unknown;
    decode(ctx: BaboonCodecContext, json: unknown): Author;
    static readonly BaboonDomainVersion = "1.0.0";
    baboonDomainVersion(): string;
    static readonly BaboonDomainIdentifier = "ori.api";
    baboonDomainIdentifier(): string;
    static readonly BaboonTypeIdentifier = "ori.api/:#Author";
    baboonTypeIdentifier(): string;
    static lazyInstance: Lazy<Author_JsonCodec>;
    static get instance(): Author_JsonCodec;
}
export declare class Author_UEBACodec {
    encode(ctx: BaboonCodecContext, value: Author, writer: BaboonBinWriter): void;
    decode(ctx: BaboonCodecContext, reader: BaboonBinReader): Author;
    static readonly BaboonDomainVersion = "1.0.0";
    baboonDomainVersion(): string;
    static readonly BaboonDomainIdentifier = "ori.api";
    baboonDomainIdentifier(): string;
    static readonly BaboonTypeIdentifier = "ori.api/:#Author";
    baboonTypeIdentifier(): string;
    static lazyInstance: Lazy<Author_UEBACodec>;
    static get instance(): Author_UEBACodec;
}
