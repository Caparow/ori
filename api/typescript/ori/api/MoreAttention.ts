import {type BaboonGeneratedLatest} from '../../BaboonSharedRuntime'
import {BaboonBinReader, BaboonBinWriter, BaboonCodecContext, BaboonDecoderFailure, BaboonEncoderFailure, BinTools, Lazy} from '../../BaboonSharedRuntime'

export class MoreAttention implements BaboonGeneratedLatest {
    private readonly _decisionsOpen: boolean;
    private readonly _blocked: boolean;
    private readonly _inProgress: boolean;
    private readonly _needsInput: boolean;
    private readonly _reviews: boolean;

    constructor(decisionsOpen: boolean, blocked: boolean, inProgress: boolean, needsInput: boolean, reviews: boolean) {
        this._decisionsOpen = decisionsOpen
        this._blocked = blocked
        this._inProgress = inProgress
        this._needsInput = needsInput
        this._reviews = reviews
    }

    public get decisionsOpen(): boolean {
        return this._decisionsOpen;
    }
    public get blocked(): boolean {
        return this._blocked;
    }
    public get inProgress(): boolean {
        return this._inProgress;
    }
    public get needsInput(): boolean {
        return this._needsInput;
    }
    public get reviews(): boolean {
        return this._reviews;
    }

    public toJSON(): Record<string, unknown> {
        return {
            decisionsOpen: this._decisionsOpen,
            blocked: this._blocked,
            inProgress: this._inProgress,
            needsInput: this._needsInput,
            reviews: this._reviews
        };
    }

    public with(overrides: {decisionsOpen?: boolean; blocked?: boolean; inProgress?: boolean; needsInput?: boolean; reviews?: boolean}): MoreAttention {
        return new MoreAttention(
            'decisionsOpen' in overrides ? overrides.decisionsOpen! : this._decisionsOpen,
            'blocked' in overrides ? overrides.blocked! : this._blocked,
            'inProgress' in overrides ? overrides.inProgress! : this._inProgress,
            'needsInput' in overrides ? overrides.needsInput! : this._needsInput,
            'reviews' in overrides ? overrides.reviews! : this._reviews
        );
    }

    public static fromPlain(obj: {decisionsOpen: boolean; blocked: boolean; inProgress: boolean; needsInput: boolean; reviews: boolean}): MoreAttention {
        return new MoreAttention(
            obj.decisionsOpen,
            obj.blocked,
            obj.inProgress,
            obj.needsInput,
            obj.reviews
        );
    }

    public static readonly BaboonDomainVersion = '1.0.0'
    public baboonDomainVersion() {
        return MoreAttention.BaboonDomainVersion
    }
    public static readonly BaboonDomainIdentifier = 'ori.api'
    public baboonDomainIdentifier() {
        return MoreAttention.BaboonDomainIdentifier
    }
    public static readonly BaboonTypeIdentifier = 'ori.api/:#MoreAttention'
    public baboonTypeIdentifier() {
        return MoreAttention.BaboonTypeIdentifier
    }
    public static readonly BaboonSameInVersions = ["1.0.0"]
    public baboonSameInVersions() {
        return MoreAttention.BaboonSameInVersions
    }
    public static readonly BaboonForwardReadable: { readonly [version: string]: string } = { "1.0.0": "identical" }
    public baboonForwardReadable() {
        return MoreAttention.BaboonForwardReadable
    }
    public static readonly BaboonMinReaderVersions: { readonly [tier: string]: string } = { "json-additive": "1.0.0", "prefix-compact": "1.0.0", "prefix-any-mode": "1.0.0", "identical": "1.0.0" }
    public baboonMinReaderVersions() {
        return MoreAttention.BaboonMinReaderVersions
    }
    public static jsonCodec(): MoreAttention_JsonCodec {
        return MoreAttention_JsonCodec.instance
    }
    public static binCodec(): MoreAttention_UEBACodec {
        return MoreAttention_UEBACodec.instance
    }
}

export class MoreAttention_JsonCodec {
    public encode(ctx: BaboonCodecContext, value: MoreAttention): unknown {
        if (this !== MoreAttention_JsonCodec.lazyInstance.value) {
          return MoreAttention_JsonCodec.lazyInstance.value.encode(ctx, value)
        }
    
        return {
            "decisionsOpen": value.decisionsOpen,
            "blocked": value.blocked,
            "inProgress": value.inProgress,
            "needsInput": value.needsInput,
            "reviews": value.reviews,
        }
    }
    public decode(ctx: BaboonCodecContext, json: unknown): MoreAttention {
        if (this !== MoreAttention_JsonCodec .lazyInstance.value) {
            return MoreAttention_JsonCodec.lazyInstance.value.decode(ctx, json)
        }
    
        const obj = json as Record<string, unknown>;
        return new MoreAttention (
            obj["decisionsOpen"] as boolean,
            obj["blocked"] as boolean,
            obj["inProgress"] as boolean,
            obj["needsInput"] as boolean,
            obj["reviews"] as boolean,
        )
    }

    public static readonly BaboonDomainVersion = '1.0.0'
    public baboonDomainVersion() {
        return MoreAttention_JsonCodec.BaboonDomainVersion
    }
    public static readonly BaboonDomainIdentifier = 'ori.api'
    public baboonDomainIdentifier() {
        return MoreAttention_JsonCodec.BaboonDomainIdentifier
    }
    public static readonly BaboonTypeIdentifier = 'ori.api/:#MoreAttention'
    public baboonTypeIdentifier() {
        return MoreAttention_JsonCodec.BaboonTypeIdentifier
    }

    public static lazyInstance = new Lazy(() => new MoreAttention_JsonCodec())
    public static get instance(): MoreAttention_JsonCodec {
        return MoreAttention_JsonCodec.lazyInstance.value
    }
}

export class MoreAttention_UEBACodec {
    public encode(ctx: BaboonCodecContext, value: MoreAttention, writer: BaboonBinWriter): void {
        if (this !== MoreAttention_UEBACodec.lazyInstance.value) {
            MoreAttention_UEBACodec.lazyInstance.value.encode(ctx, value, writer); return;
        }
    
        if (ctx.useIndices) {
            BinTools.writeByte(writer, 0x01);
            const buffer = new BaboonBinWriter();
            {
                const before = buffer.position();
                
                BinTools.writeBool(buffer, value.decisionsOpen);
                const after = buffer.position();
                const length = after - before;
                if (!(length === 1)) throw new BaboonEncoderFailure("Invalid UEBA field length: " + length);
                
            }
            {
                const before = buffer.position();
                
                BinTools.writeBool(buffer, value.blocked);
                const after = buffer.position();
                const length = after - before;
                if (!(length === 1)) throw new BaboonEncoderFailure("Invalid UEBA field length: " + length);
                
            }
            {
                const before = buffer.position();
                
                BinTools.writeBool(buffer, value.inProgress);
                const after = buffer.position();
                const length = after - before;
                if (!(length === 1)) throw new BaboonEncoderFailure("Invalid UEBA field length: " + length);
                
            }
            {
                const before = buffer.position();
                
                BinTools.writeBool(buffer, value.needsInput);
                const after = buffer.position();
                const length = after - before;
                if (!(length === 1)) throw new BaboonEncoderFailure("Invalid UEBA field length: " + length);
                
            }
            {
                const before = buffer.position();
                
                BinTools.writeBool(buffer, value.reviews);
                const after = buffer.position();
                const length = after - before;
                if (!(length === 1)) throw new BaboonEncoderFailure("Invalid UEBA field length: " + length);
                
            }
            writer.writeAll(buffer.toBytes());
        } else {
            BinTools.writeByte(writer, 0x00)
            BinTools.writeBool(writer, value.decisionsOpen);
            BinTools.writeBool(writer, value.blocked);
            BinTools.writeBool(writer, value.inProgress);
            BinTools.writeBool(writer, value.needsInput);
            BinTools.writeBool(writer, value.reviews);
        }
    }
    
    public decode(ctx: BaboonCodecContext, reader: BaboonBinReader): MoreAttention {
        if (this !== MoreAttention_UEBACodec .lazyInstance.value) {
            return MoreAttention_UEBACodec.lazyInstance.value.decode(ctx, reader)
        }
    
        const indexCount = BinTools.consumeIndex(reader, 0);
        if (ctx.useIndices && indexCount !== 0) throw new BaboonDecoderFailure("Unexpected UEBA index count: " + indexCount);
        const decisionsOpen = BinTools.readBool(reader);
        const blocked = BinTools.readBool(reader);
        const inProgress = BinTools.readBool(reader);
        const needsInput = BinTools.readBool(reader);
        const reviews = BinTools.readBool(reader);
        return new MoreAttention(
            decisionsOpen,
            blocked,
            inProgress,
            needsInput,
            reviews,
        );
    }

    public static readonly BaboonDomainVersion = '1.0.0'
    public baboonDomainVersion() {
        return MoreAttention_UEBACodec.BaboonDomainVersion
    }
    public static readonly BaboonDomainIdentifier = 'ori.api'
    public baboonDomainIdentifier() {
        return MoreAttention_UEBACodec.BaboonDomainIdentifier
    }
    public static readonly BaboonTypeIdentifier = 'ori.api/:#MoreAttention'
    public baboonTypeIdentifier() {
        return MoreAttention_UEBACodec.BaboonTypeIdentifier
    }

    public static lazyInstance = new Lazy(() => new MoreAttention_UEBACodec())
    public static get instance(): MoreAttention_UEBACodec {
        return MoreAttention_UEBACodec.lazyInstance.value
    }
}