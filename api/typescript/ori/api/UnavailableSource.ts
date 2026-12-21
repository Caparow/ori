import {type BaboonGeneratedLatest} from '../../BaboonSharedRuntime'
import {BaboonBinReader, BaboonBinWriter, BaboonCodecContext, BaboonDecoderFailure, BaboonEncoderFailure, BaboonInt64, BinTools, Lazy} from '../../BaboonSharedRuntime'

export class UnavailableSource implements BaboonGeneratedLatest {
    private readonly _sourceId: bigint;
    private readonly _state: string;
    private readonly _label: string;
    private readonly _location: string;

    constructor(sourceId: bigint, state: string, label: string, location: string) {
        this._sourceId = sourceId
        this._state = state
        this._label = label
        this._location = location
    }

    public get sourceId(): bigint {
        return this._sourceId;
    }
    public get state(): string {
        return this._state;
    }
    public get label(): string {
        return this._label;
    }
    public get location(): string {
        return this._location;
    }

    public toJSON(): Record<string, unknown> {
        return {
            sourceId: this._sourceId,
            state: this._state,
            label: this._label,
            location: this._location
        };
    }

    public with(overrides: {sourceId?: bigint; state?: string; label?: string; location?: string}): UnavailableSource {
        return new UnavailableSource(
            'sourceId' in overrides ? overrides.sourceId! : this._sourceId,
            'state' in overrides ? overrides.state! : this._state,
            'label' in overrides ? overrides.label! : this._label,
            'location' in overrides ? overrides.location! : this._location
        );
    }

    public static fromPlain(obj: {sourceId: bigint; state: string; label: string; location: string}): UnavailableSource {
        return new UnavailableSource(
            obj.sourceId,
            obj.state,
            obj.label,
            obj.location
        );
    }

    public static readonly BaboonDomainVersion = '1.0.0'
    public baboonDomainVersion() {
        return UnavailableSource.BaboonDomainVersion
    }
    public static readonly BaboonDomainIdentifier = 'ori.api'
    public baboonDomainIdentifier() {
        return UnavailableSource.BaboonDomainIdentifier
    }
    public static readonly BaboonTypeIdentifier = 'ori.api/:#UnavailableSource'
    public baboonTypeIdentifier() {
        return UnavailableSource.BaboonTypeIdentifier
    }
    public static readonly BaboonSameInVersions = ["1.0.0"]
    public baboonSameInVersions() {
        return UnavailableSource.BaboonSameInVersions
    }
    public static readonly BaboonForwardReadable: { readonly [version: string]: string } = { "1.0.0": "identical" }
    public baboonForwardReadable() {
        return UnavailableSource.BaboonForwardReadable
    }
    public static readonly BaboonMinReaderVersions: { readonly [tier: string]: string } = { "json-additive": "1.0.0", "prefix-compact": "1.0.0", "prefix-any-mode": "1.0.0", "identical": "1.0.0" }
    public baboonMinReaderVersions() {
        return UnavailableSource.BaboonMinReaderVersions
    }
    public static jsonCodec(): UnavailableSource_JsonCodec {
        return UnavailableSource_JsonCodec.instance
    }
    public static binCodec(): UnavailableSource_UEBACodec {
        return UnavailableSource_UEBACodec.instance
    }
}

export class UnavailableSource_JsonCodec {
    public encode(ctx: BaboonCodecContext, value: UnavailableSource): unknown {
        if (this !== UnavailableSource_JsonCodec.lazyInstance.value) {
          return UnavailableSource_JsonCodec.lazyInstance.value.encode(ctx, value)
        }
    
        return {
            "sourceId": value.sourceId.toString(),
            "state": value.state,
            "label": value.label,
            "location": value.location,
        }
    }
    public decode(ctx: BaboonCodecContext, json: unknown): UnavailableSource {
        if (this !== UnavailableSource_JsonCodec .lazyInstance.value) {
            return UnavailableSource_JsonCodec.lazyInstance.value.decode(ctx, json)
        }
    
        const obj = json as Record<string, unknown>;
        return new UnavailableSource (
            BaboonInt64.read(obj["sourceId"], "i64/u64"),
            obj["state"] as string,
            obj["label"] as string,
            obj["location"] as string,
        )
    }

    public static readonly BaboonDomainVersion = '1.0.0'
    public baboonDomainVersion() {
        return UnavailableSource_JsonCodec.BaboonDomainVersion
    }
    public static readonly BaboonDomainIdentifier = 'ori.api'
    public baboonDomainIdentifier() {
        return UnavailableSource_JsonCodec.BaboonDomainIdentifier
    }
    public static readonly BaboonTypeIdentifier = 'ori.api/:#UnavailableSource'
    public baboonTypeIdentifier() {
        return UnavailableSource_JsonCodec.BaboonTypeIdentifier
    }

    public static lazyInstance = new Lazy(() => new UnavailableSource_JsonCodec())
    public static get instance(): UnavailableSource_JsonCodec {
        return UnavailableSource_JsonCodec.lazyInstance.value
    }
}

export class UnavailableSource_UEBACodec {
    public encode(ctx: BaboonCodecContext, value: UnavailableSource, writer: BaboonBinWriter): void {
        if (this !== UnavailableSource_UEBACodec.lazyInstance.value) {
            UnavailableSource_UEBACodec.lazyInstance.value.encode(ctx, value, writer); return;
        }
    
        if (ctx.useIndices) {
            BinTools.writeByte(writer, 0x01);
            const buffer = new BaboonBinWriter();
            {
                const before = buffer.position();
                
                BinTools.writeI64(buffer, value.sourceId);
                const after = buffer.position();
                const length = after - before;
                if (!(length === 8)) throw new BaboonEncoderFailure("Invalid UEBA field length: " + length);
                
            }
            {
                const before = buffer.position();
                if (before > 2147483647) throw new BaboonEncoderFailure("UEBA index offset exceeds i32");
            BinTools.writeI32(writer, before);
                BinTools.writeString(buffer, value.state);
                const after = buffer.position();
                const length = after - before;
                if (!(length >= 1)) throw new BaboonEncoderFailure("Invalid UEBA field length: " + length);
                if (!(length <= 2147483647)) throw new BaboonEncoderFailure("Invalid UEBA field length: " + length);
                BinTools.writeI32(writer, length);
            }
            {
                const before = buffer.position();
                if (before > 2147483647) throw new BaboonEncoderFailure("UEBA index offset exceeds i32");
            BinTools.writeI32(writer, before);
                BinTools.writeString(buffer, value.label);
                const after = buffer.position();
                const length = after - before;
                if (!(length >= 1)) throw new BaboonEncoderFailure("Invalid UEBA field length: " + length);
                if (!(length <= 2147483647)) throw new BaboonEncoderFailure("Invalid UEBA field length: " + length);
                BinTools.writeI32(writer, length);
            }
            {
                const before = buffer.position();
                if (before > 2147483647) throw new BaboonEncoderFailure("UEBA index offset exceeds i32");
            BinTools.writeI32(writer, before);
                BinTools.writeString(buffer, value.location);
                const after = buffer.position();
                const length = after - before;
                if (!(length >= 1)) throw new BaboonEncoderFailure("Invalid UEBA field length: " + length);
                if (!(length <= 2147483647)) throw new BaboonEncoderFailure("Invalid UEBA field length: " + length);
                BinTools.writeI32(writer, length);
            }
            writer.writeAll(buffer.toBytes());
        } else {
            BinTools.writeByte(writer, 0x00)
            BinTools.writeI64(writer, value.sourceId);
            BinTools.writeString(writer, value.state);
            BinTools.writeString(writer, value.label);
            BinTools.writeString(writer, value.location);
        }
    }
    
    public decode(ctx: BaboonCodecContext, reader: BaboonBinReader): UnavailableSource {
        if (this !== UnavailableSource_UEBACodec .lazyInstance.value) {
            return UnavailableSource_UEBACodec.lazyInstance.value.decode(ctx, reader)
        }
    
        const indexCount = BinTools.consumeIndex(reader, 3);
        if (ctx.useIndices && indexCount !== 3) throw new BaboonDecoderFailure("Unexpected UEBA index count: " + indexCount);
        const sourceId = BinTools.readI64(reader);
        const state = BinTools.readString(reader);
        const label = BinTools.readString(reader);
        const location = BinTools.readString(reader);
        return new UnavailableSource(
            sourceId,
            state,
            label,
            location,
        );
    }

    public static readonly BaboonDomainVersion = '1.0.0'
    public baboonDomainVersion() {
        return UnavailableSource_UEBACodec.BaboonDomainVersion
    }
    public static readonly BaboonDomainIdentifier = 'ori.api'
    public baboonDomainIdentifier() {
        return UnavailableSource_UEBACodec.BaboonDomainIdentifier
    }
    public static readonly BaboonTypeIdentifier = 'ori.api/:#UnavailableSource'
    public baboonTypeIdentifier() {
        return UnavailableSource_UEBACodec.BaboonTypeIdentifier
    }

    public static lazyInstance = new Lazy(() => new UnavailableSource_UEBACodec())
    public static get instance(): UnavailableSource_UEBACodec {
        return UnavailableSource_UEBACodec.lazyInstance.value
    }
}