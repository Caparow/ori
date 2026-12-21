import { type BaboonGeneratedLatest } from '../../../../BaboonSharedRuntime';
import { BaboonBinReader, BaboonBinWriter, BaboonCodecContext, Lazy } from '../../../../BaboonSharedRuntime';
import { Coverage } from '../../Coverage';
import { SearchHit } from '../../SearchHit';
export declare class Out implements BaboonGeneratedLatest {
    private readonly _items;
    private readonly _partial;
    private readonly _unavailableCount;
    private readonly _coverage;
    private readonly _lexicalMatches;
    private readonly _nextCursor;
    constructor(items: Array<SearchHit>, partial: boolean, unavailableCount: bigint, coverage: Array<Coverage> | undefined, lexicalMatches: bigint | undefined, nextCursor: string | undefined);
    get items(): Array<SearchHit>;
    get partial(): boolean;
    get unavailableCount(): bigint;
    get coverage(): Array<Coverage> | undefined;
    get lexicalMatches(): bigint | undefined;
    get nextCursor(): string | undefined;
    toJSON(): Record<string, unknown>;
    with(overrides: {
        items?: Array<SearchHit>;
        partial?: boolean;
        unavailableCount?: bigint;
        coverage?: Array<Coverage> | undefined;
        lexicalMatches?: bigint | undefined;
        nextCursor?: string | undefined;
    }): Out;
    static fromPlain(obj: {
        items: Array<SearchHit>;
        partial: boolean;
        unavailableCount: bigint;
        coverage: Array<Coverage> | undefined;
        lexicalMatches: bigint | undefined;
        nextCursor: string | undefined;
    }): Out;
    static readonly BaboonDomainVersion = "1.0.0";
    baboonDomainVersion(): string;
    static readonly BaboonDomainIdentifier = "ori.api";
    baboonDomainIdentifier(): string;
    static readonly BaboonTypeIdentifier = "ori.api/SearchService/searchQuery#out";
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
    static jsonCodec(): Out_JsonCodec;
    static binCodec(): Out_UEBACodec;
}
export declare class Out_JsonCodec {
    encode(ctx: BaboonCodecContext, value: Out): unknown;
    decode(ctx: BaboonCodecContext, json: unknown): Out;
    static readonly BaboonDomainVersion = "1.0.0";
    baboonDomainVersion(): string;
    static readonly BaboonDomainIdentifier = "ori.api";
    baboonDomainIdentifier(): string;
    static readonly BaboonTypeIdentifier = "ori.api/SearchService/searchQuery#out";
    baboonTypeIdentifier(): string;
    static lazyInstance: Lazy<Out_JsonCodec>;
    static get instance(): Out_JsonCodec;
}
export declare class Out_UEBACodec {
    encode(ctx: BaboonCodecContext, value: Out, writer: BaboonBinWriter): void;
    decode(ctx: BaboonCodecContext, reader: BaboonBinReader): Out;
    static readonly BaboonDomainVersion = "1.0.0";
    baboonDomainVersion(): string;
    static readonly BaboonDomainIdentifier = "ori.api";
    baboonDomainIdentifier(): string;
    static readonly BaboonTypeIdentifier = "ori.api/SearchService/searchQuery#out";
    baboonTypeIdentifier(): string;
    static lazyInstance: Lazy<Out_UEBACodec>;
    static get instance(): Out_UEBACodec;
}
