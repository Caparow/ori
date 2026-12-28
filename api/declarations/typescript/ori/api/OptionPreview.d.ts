import { type BaboonGeneratedLatest } from '../../BaboonSharedRuntime';
import { BaboonBinReader, BaboonBinWriter, BaboonCodecContext, Lazy } from '../../BaboonSharedRuntime';
export declare class OptionPreview implements BaboonGeneratedLatest {
    private readonly _label;
    private readonly _truncated;
    constructor(label: string, truncated: boolean);
    get label(): string;
    get truncated(): boolean;
    toJSON(): Record<string, unknown>;
    with(overrides: {
        label?: string;
        truncated?: boolean;
    }): OptionPreview;
    static fromPlain(obj: {
        label: string;
        truncated: boolean;
    }): OptionPreview;
    static readonly BaboonDomainVersion = "1.0.0";
    baboonDomainVersion(): string;
    static readonly BaboonDomainIdentifier = "ori.api";
    baboonDomainIdentifier(): string;
    static readonly BaboonTypeIdentifier = "ori.api/:#OptionPreview";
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
    static jsonCodec(): OptionPreview_JsonCodec;
    static binCodec(): OptionPreview_UEBACodec;
}
export declare class OptionPreview_JsonCodec {
    encode(ctx: BaboonCodecContext, value: OptionPreview): unknown;
    decode(ctx: BaboonCodecContext, json: unknown): OptionPreview;
    static readonly BaboonDomainVersion = "1.0.0";
    baboonDomainVersion(): string;
    static readonly BaboonDomainIdentifier = "ori.api";
    baboonDomainIdentifier(): string;
    static readonly BaboonTypeIdentifier = "ori.api/:#OptionPreview";
    baboonTypeIdentifier(): string;
    static lazyInstance: Lazy<OptionPreview_JsonCodec>;
    static get instance(): OptionPreview_JsonCodec;
}
export declare class OptionPreview_UEBACodec {
    encode(ctx: BaboonCodecContext, value: OptionPreview, writer: BaboonBinWriter): void;
    decode(ctx: BaboonCodecContext, reader: BaboonBinReader): OptionPreview;
    static readonly BaboonDomainVersion = "1.0.0";
    baboonDomainVersion(): string;
    static readonly BaboonDomainIdentifier = "ori.api";
    baboonDomainIdentifier(): string;
    static readonly BaboonTypeIdentifier = "ori.api/:#OptionPreview";
    baboonTypeIdentifier(): string;
    static lazyInstance: Lazy<OptionPreview_UEBACodec>;
    static get instance(): OptionPreview_UEBACodec;
}
