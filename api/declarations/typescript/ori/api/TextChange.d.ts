import { type BaboonGeneratedLatest } from '../../BaboonSharedRuntime';
import { BaboonBinReader, BaboonBinWriter, BaboonCodecContext, Lazy } from '../../BaboonSharedRuntime';
export declare class TextChange implements BaboonGeneratedLatest {
    private readonly _value;
    constructor(value: string | undefined);
    get value(): string | undefined;
    toJSON(): Record<string, unknown>;
    with(overrides: {
        value?: string | undefined;
    }): TextChange;
    static fromPlain(obj: {
        value: string | undefined;
    }): TextChange;
    static readonly BaboonDomainVersion = "1.0.0";
    baboonDomainVersion(): string;
    static readonly BaboonDomainIdentifier = "ori.api";
    baboonDomainIdentifier(): string;
    static readonly BaboonTypeIdentifier = "ori.api/:#TextChange";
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
    static jsonCodec(): TextChange_JsonCodec;
    static binCodec(): TextChange_UEBACodec;
}
export declare class TextChange_JsonCodec {
    encode(ctx: BaboonCodecContext, value: TextChange): unknown;
    decode(ctx: BaboonCodecContext, json: unknown): TextChange;
    static readonly BaboonDomainVersion = "1.0.0";
    baboonDomainVersion(): string;
    static readonly BaboonDomainIdentifier = "ori.api";
    baboonDomainIdentifier(): string;
    static readonly BaboonTypeIdentifier = "ori.api/:#TextChange";
    baboonTypeIdentifier(): string;
    static lazyInstance: Lazy<TextChange_JsonCodec>;
    static get instance(): TextChange_JsonCodec;
}
export declare class TextChange_UEBACodec {
    encode(ctx: BaboonCodecContext, value: TextChange, writer: BaboonBinWriter): void;
    decode(ctx: BaboonCodecContext, reader: BaboonBinReader): TextChange;
    static readonly BaboonDomainVersion = "1.0.0";
    baboonDomainVersion(): string;
    static readonly BaboonDomainIdentifier = "ori.api";
    baboonDomainIdentifier(): string;
    static readonly BaboonTypeIdentifier = "ori.api/:#TextChange";
    baboonTypeIdentifier(): string;
    static lazyInstance: Lazy<TextChange_UEBACodec>;
    static get instance(): TextChange_UEBACodec;
}
