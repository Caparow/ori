import { type BaboonGeneratedLatest } from '../../../../BaboonSharedRuntime';
import { BaboonBinReader, BaboonBinWriter, BaboonCodecContext, Lazy } from '../../../../BaboonSharedRuntime';
export declare class Out implements BaboonGeneratedLatest {
    private readonly _semanticSearch;
    private readonly _semanticFix;
    constructor(semanticSearch: boolean, semanticFix: string | undefined);
    get semanticSearch(): boolean;
    get semanticFix(): string | undefined;
    toJSON(): Record<string, unknown>;
    with(overrides: {
        semanticSearch?: boolean;
        semanticFix?: string | undefined;
    }): Out;
    static fromPlain(obj: {
        semanticSearch: boolean;
        semanticFix: string | undefined;
    }): Out;
    static readonly BaboonDomainVersion = "1.0.0";
    baboonDomainVersion(): string;
    static readonly BaboonDomainIdentifier = "ori.api";
    baboonDomainIdentifier(): string;
    static readonly BaboonTypeIdentifier = "ori.api/StatusService/settings#out";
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
    static readonly BaboonTypeIdentifier = "ori.api/StatusService/settings#out";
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
    static readonly BaboonTypeIdentifier = "ori.api/StatusService/settings#out";
    baboonTypeIdentifier(): string;
    static lazyInstance: Lazy<Out_UEBACodec>;
    static get instance(): Out_UEBACodec;
}
