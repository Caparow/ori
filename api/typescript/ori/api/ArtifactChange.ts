import {type BaboonGeneratedLatest} from '../../BaboonSharedRuntime'
import {BaboonBinReader, BaboonBinWriter, BaboonCodecContext, BaboonDecoderFailure, BaboonEncoderFailure, BaboonInt64, BinTools, Lazy} from '../../BaboonSharedRuntime'

export class ArtifactChange implements BaboonGeneratedLatest {
    private readonly _name: string;
    private readonly _previousRevision: bigint | undefined;
    private readonly _revision: bigint | undefined;

    constructor(name: string, previousRevision: bigint | undefined, revision: bigint | undefined) {
        this._name = name
        this._previousRevision = previousRevision
        this._revision = revision
    }

    public get name(): string {
        return this._name;
    }
    public get previousRevision(): bigint | undefined {
        return this._previousRevision;
    }
    public get revision(): bigint | undefined {
        return this._revision;
    }

    public toJSON(): Record<string, unknown> {
        return {
            name: this._name,
            previousRevision: this._previousRevision !== undefined ? this._previousRevision : undefined,
            revision: this._revision !== undefined ? this._revision : undefined
        };
    }

    public with(overrides: {name?: string; previousRevision?: bigint | undefined; revision?: bigint | undefined}): ArtifactChange {
        return new ArtifactChange(
            'name' in overrides ? overrides.name! : this._name,
            'previousRevision' in overrides ? overrides.previousRevision! : this._previousRevision,
            'revision' in overrides ? overrides.revision! : this._revision
        );
    }

    public static fromPlain(obj: {name: string; previousRevision: bigint | undefined; revision: bigint | undefined}): ArtifactChange {
        return new ArtifactChange(
            obj.name,
            obj.previousRevision,
            obj.revision
        );
    }

    public static readonly BaboonDomainVersion = '1.0.0'
    public baboonDomainVersion() {
        return ArtifactChange.BaboonDomainVersion
    }
    public static readonly BaboonDomainIdentifier = 'ori.api'
    public baboonDomainIdentifier() {
        return ArtifactChange.BaboonDomainIdentifier
    }
    public static readonly BaboonTypeIdentifier = 'ori.api/:#ArtifactChange'
    public baboonTypeIdentifier() {
        return ArtifactChange.BaboonTypeIdentifier
    }
    public static readonly BaboonSameInVersions = ["1.0.0"]
    public baboonSameInVersions() {
        return ArtifactChange.BaboonSameInVersions
    }
    public static readonly BaboonForwardReadable: { readonly [version: string]: string } = { "1.0.0": "identical" }
    public baboonForwardReadable() {
        return ArtifactChange.BaboonForwardReadable
    }
    public static readonly BaboonMinReaderVersions: { readonly [tier: string]: string } = { "json-additive": "1.0.0", "prefix-compact": "1.0.0", "prefix-any-mode": "1.0.0", "identical": "1.0.0" }
    public baboonMinReaderVersions() {
        return ArtifactChange.BaboonMinReaderVersions
    }
    public static jsonCodec(): ArtifactChange_JsonCodec {
        return ArtifactChange_JsonCodec.instance
    }
    public static binCodec(): ArtifactChange_UEBACodec {
        return ArtifactChange_UEBACodec.instance
    }
}

export class ArtifactChange_JsonCodec {
    public encode(ctx: BaboonCodecContext, value: ArtifactChange): unknown {
        if (this !== ArtifactChange_JsonCodec.lazyInstance.value) {
          return ArtifactChange_JsonCodec.lazyInstance.value.encode(ctx, value)
        }
    
        return {
            "name": value.name,
            "previousRevision": value.previousRevision === undefined ? null : value.previousRevision.toString(),
            "revision": value.revision === undefined ? null : value.revision.toString(),
        }
    }
    public decode(ctx: BaboonCodecContext, json: unknown): ArtifactChange {
        if (this !== ArtifactChange_JsonCodec .lazyInstance.value) {
            return ArtifactChange_JsonCodec.lazyInstance.value.decode(ctx, json)
        }
    
        const obj = json as Record<string, unknown>;
        return new ArtifactChange (
            obj["name"] as string,
            obj["previousRevision"] === undefined || obj["previousRevision"] === null ? undefined : obj["previousRevision"] === undefined || obj["previousRevision"] === null ? undefined : BaboonInt64.read(obj["previousRevision"], "i64/u64"),
            obj["revision"] === undefined || obj["revision"] === null ? undefined : obj["revision"] === undefined || obj["revision"] === null ? undefined : BaboonInt64.read(obj["revision"], "i64/u64"),
        )
    }

    public static readonly BaboonDomainVersion = '1.0.0'
    public baboonDomainVersion() {
        return ArtifactChange_JsonCodec.BaboonDomainVersion
    }
    public static readonly BaboonDomainIdentifier = 'ori.api'
    public baboonDomainIdentifier() {
        return ArtifactChange_JsonCodec.BaboonDomainIdentifier
    }
    public static readonly BaboonTypeIdentifier = 'ori.api/:#ArtifactChange'
    public baboonTypeIdentifier() {
        return ArtifactChange_JsonCodec.BaboonTypeIdentifier
    }

    public static lazyInstance = new Lazy(() => new ArtifactChange_JsonCodec())
    public static get instance(): ArtifactChange_JsonCodec {
        return ArtifactChange_JsonCodec.lazyInstance.value
    }
}

export class ArtifactChange_UEBACodec {
    public encode(ctx: BaboonCodecContext, value: ArtifactChange, writer: BaboonBinWriter): void {
        if (this !== ArtifactChange_UEBACodec.lazyInstance.value) {
            ArtifactChange_UEBACodec.lazyInstance.value.encode(ctx, value, writer); return;
        }
    
        if (ctx.useIndices) {
            BinTools.writeByte(writer, 0x01);
            const buffer = new BaboonBinWriter();
            {
                const before = buffer.position();
                if (before > 2147483647) throw new BaboonEncoderFailure("UEBA index offset exceeds i32");
            BinTools.writeI32(writer, before);
                BinTools.writeString(buffer, value.name);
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
                if (value.previousRevision === undefined) {
                BinTools.writeByte(buffer, 0);
            } else {
                BinTools.writeByte(buffer, 1);
                BinTools.writeI64(buffer, value.previousRevision);
            }
                const after = buffer.position();
                const length = after - before;
                if (!(length >= 1)) throw new BaboonEncoderFailure("Invalid UEBA field length: " + length);
                if (!([9, 1].includes(length))) throw new BaboonEncoderFailure("Invalid UEBA field length: " + length);
                BinTools.writeI32(writer, length);
            }
            {
                const before = buffer.position();
                if (before > 2147483647) throw new BaboonEncoderFailure("UEBA index offset exceeds i32");
            BinTools.writeI32(writer, before);
                if (value.revision === undefined) {
                BinTools.writeByte(buffer, 0);
            } else {
                BinTools.writeByte(buffer, 1);
                BinTools.writeI64(buffer, value.revision);
            }
                const after = buffer.position();
                const length = after - before;
                if (!(length >= 1)) throw new BaboonEncoderFailure("Invalid UEBA field length: " + length);
                if (!([9, 1].includes(length))) throw new BaboonEncoderFailure("Invalid UEBA field length: " + length);
                BinTools.writeI32(writer, length);
            }
            writer.writeAll(buffer.toBytes());
        } else {
            BinTools.writeByte(writer, 0x00)
            BinTools.writeString(writer, value.name);
            if (value.previousRevision === undefined) {
                BinTools.writeByte(writer, 0);
            } else {
                BinTools.writeByte(writer, 1);
                BinTools.writeI64(writer, value.previousRevision);
            }
            if (value.revision === undefined) {
                BinTools.writeByte(writer, 0);
            } else {
                BinTools.writeByte(writer, 1);
                BinTools.writeI64(writer, value.revision);
            }
        }
    }
    
    public decode(ctx: BaboonCodecContext, reader: BaboonBinReader): ArtifactChange {
        if (this !== ArtifactChange_UEBACodec .lazyInstance.value) {
            return ArtifactChange_UEBACodec.lazyInstance.value.decode(ctx, reader)
        }
    
        const indexCount = BinTools.consumeIndex(reader, 3);
        if (ctx.useIndices && indexCount !== 3) throw new BaboonDecoderFailure("Unexpected UEBA index count: " + indexCount);
        const name = BinTools.readString(reader);
        const previousRevision = (BinTools.readByte(reader) === 0 ? undefined : BinTools.readI64(reader));
        const revision = (BinTools.readByte(reader) === 0 ? undefined : BinTools.readI64(reader));
        return new ArtifactChange(
            name,
            previousRevision,
            revision,
        );
    }

    public static readonly BaboonDomainVersion = '1.0.0'
    public baboonDomainVersion() {
        return ArtifactChange_UEBACodec.BaboonDomainVersion
    }
    public static readonly BaboonDomainIdentifier = 'ori.api'
    public baboonDomainIdentifier() {
        return ArtifactChange_UEBACodec.BaboonDomainIdentifier
    }
    public static readonly BaboonTypeIdentifier = 'ori.api/:#ArtifactChange'
    public baboonTypeIdentifier() {
        return ArtifactChange_UEBACodec.BaboonTypeIdentifier
    }

    public static lazyInstance = new Lazy(() => new ArtifactChange_UEBACodec())
    public static get instance(): ArtifactChange_UEBACodec {
        return ArtifactChange_UEBACodec.lazyInstance.value
    }
}