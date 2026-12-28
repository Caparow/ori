import {type BaboonGeneratedLatest} from '../../BaboonSharedRuntime'
import {BaboonBinReader, BaboonBinWriter, BaboonCodecContext, BaboonDecoderFailure, BaboonEncoderFailure, BaboonInt64, BinTools, Lazy} from '../../BaboonSharedRuntime'

export class ArtifactTarget implements BaboonGeneratedLatest {
    private readonly _task: string | undefined;
    private readonly _name: string;
    private readonly _ifRevision: bigint;

    constructor(task: string | undefined, name: string, ifRevision: bigint) {
        this._task = task
        this._name = name
        this._ifRevision = ifRevision
    }

    public get task(): string | undefined {
        return this._task;
    }
    public get name(): string {
        return this._name;
    }
    public get ifRevision(): bigint {
        return this._ifRevision;
    }

    public toJSON(): Record<string, unknown> {
        return {
            task: this._task !== undefined ? this._task : undefined,
            name: this._name,
            ifRevision: this._ifRevision
        };
    }

    public with(overrides: {task?: string | undefined; name?: string; ifRevision?: bigint}): ArtifactTarget {
        return new ArtifactTarget(
            'task' in overrides ? overrides.task! : this._task,
            'name' in overrides ? overrides.name! : this._name,
            'ifRevision' in overrides ? overrides.ifRevision! : this._ifRevision
        );
    }

    public static fromPlain(obj: {task: string | undefined; name: string; ifRevision: bigint}): ArtifactTarget {
        return new ArtifactTarget(
            obj.task,
            obj.name,
            obj.ifRevision
        );
    }

    public static readonly BaboonDomainVersion = '1.0.0'
    public baboonDomainVersion() {
        return ArtifactTarget.BaboonDomainVersion
    }
    public static readonly BaboonDomainIdentifier = 'ori.api'
    public baboonDomainIdentifier() {
        return ArtifactTarget.BaboonDomainIdentifier
    }
    public static readonly BaboonTypeIdentifier = 'ori.api/:#ArtifactTarget'
    public baboonTypeIdentifier() {
        return ArtifactTarget.BaboonTypeIdentifier
    }
    public static readonly BaboonSameInVersions = ["1.0.0"]
    public baboonSameInVersions() {
        return ArtifactTarget.BaboonSameInVersions
    }
    public static readonly BaboonForwardReadable: { readonly [version: string]: string } = { "1.0.0": "identical" }
    public baboonForwardReadable() {
        return ArtifactTarget.BaboonForwardReadable
    }
    public static readonly BaboonMinReaderVersions: { readonly [tier: string]: string } = { "json-additive": "1.0.0", "prefix-compact": "1.0.0", "prefix-any-mode": "1.0.0", "identical": "1.0.0" }
    public baboonMinReaderVersions() {
        return ArtifactTarget.BaboonMinReaderVersions
    }
    public static jsonCodec(): ArtifactTarget_JsonCodec {
        return ArtifactTarget_JsonCodec.instance
    }
    public static binCodec(): ArtifactTarget_UEBACodec {
        return ArtifactTarget_UEBACodec.instance
    }
}

export class ArtifactTarget_JsonCodec {
    public encode(ctx: BaboonCodecContext, value: ArtifactTarget): unknown {
        if (this !== ArtifactTarget_JsonCodec.lazyInstance.value) {
          return ArtifactTarget_JsonCodec.lazyInstance.value.encode(ctx, value)
        }
    
        return {
            "task": value.task === undefined ? null : value.task,
            "name": value.name,
            "ifRevision": value.ifRevision.toString(),
        }
    }
    public decode(ctx: BaboonCodecContext, json: unknown): ArtifactTarget {
        if (this !== ArtifactTarget_JsonCodec .lazyInstance.value) {
            return ArtifactTarget_JsonCodec.lazyInstance.value.decode(ctx, json)
        }
    
        const obj = json as Record<string, unknown>;
        return new ArtifactTarget (
            obj["task"] === undefined || obj["task"] === null ? undefined : obj["task"] === undefined || obj["task"] === null ? undefined : obj["task"] as string,
            obj["name"] as string,
            BaboonInt64.read(obj["ifRevision"], "i64/u64"),
        )
    }

    public static readonly BaboonDomainVersion = '1.0.0'
    public baboonDomainVersion() {
        return ArtifactTarget_JsonCodec.BaboonDomainVersion
    }
    public static readonly BaboonDomainIdentifier = 'ori.api'
    public baboonDomainIdentifier() {
        return ArtifactTarget_JsonCodec.BaboonDomainIdentifier
    }
    public static readonly BaboonTypeIdentifier = 'ori.api/:#ArtifactTarget'
    public baboonTypeIdentifier() {
        return ArtifactTarget_JsonCodec.BaboonTypeIdentifier
    }

    public static lazyInstance = new Lazy(() => new ArtifactTarget_JsonCodec())
    public static get instance(): ArtifactTarget_JsonCodec {
        return ArtifactTarget_JsonCodec.lazyInstance.value
    }
}

export class ArtifactTarget_UEBACodec {
    public encode(ctx: BaboonCodecContext, value: ArtifactTarget, writer: BaboonBinWriter): void {
        if (this !== ArtifactTarget_UEBACodec.lazyInstance.value) {
            ArtifactTarget_UEBACodec.lazyInstance.value.encode(ctx, value, writer); return;
        }
    
        if (ctx.useIndices) {
            BinTools.writeByte(writer, 0x01);
            const buffer = new BaboonBinWriter();
            {
                const before = buffer.position();
                if (before > 2147483647) throw new BaboonEncoderFailure("UEBA index offset exceeds i32");
            BinTools.writeI32(writer, before);
                if (value.task === undefined) {
                BinTools.writeByte(buffer, 0);
            } else {
                BinTools.writeByte(buffer, 1);
                BinTools.writeString(buffer, value.task);
            }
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
                BinTools.writeString(buffer, value.name);
                const after = buffer.position();
                const length = after - before;
                if (!(length >= 1)) throw new BaboonEncoderFailure("Invalid UEBA field length: " + length);
                if (!(length <= 2147483647)) throw new BaboonEncoderFailure("Invalid UEBA field length: " + length);
                BinTools.writeI32(writer, length);
            }
            {
                const before = buffer.position();
                
                BinTools.writeI64(buffer, value.ifRevision);
                const after = buffer.position();
                const length = after - before;
                if (!(length === 8)) throw new BaboonEncoderFailure("Invalid UEBA field length: " + length);
                
            }
            writer.writeAll(buffer.toBytes());
        } else {
            BinTools.writeByte(writer, 0x00)
            if (value.task === undefined) {
                BinTools.writeByte(writer, 0);
            } else {
                BinTools.writeByte(writer, 1);
                BinTools.writeString(writer, value.task);
            }
            BinTools.writeString(writer, value.name);
            BinTools.writeI64(writer, value.ifRevision);
        }
    }
    
    public decode(ctx: BaboonCodecContext, reader: BaboonBinReader): ArtifactTarget {
        if (this !== ArtifactTarget_UEBACodec .lazyInstance.value) {
            return ArtifactTarget_UEBACodec.lazyInstance.value.decode(ctx, reader)
        }
    
        const indexCount = BinTools.consumeIndex(reader, 2);
        if (ctx.useIndices && indexCount !== 2) throw new BaboonDecoderFailure("Unexpected UEBA index count: " + indexCount);
        const task = (BinTools.readByte(reader) === 0 ? undefined : BinTools.readString(reader));
        const name = BinTools.readString(reader);
        const ifRevision = BinTools.readI64(reader);
        return new ArtifactTarget(
            task,
            name,
            ifRevision,
        );
    }

    public static readonly BaboonDomainVersion = '1.0.0'
    public baboonDomainVersion() {
        return ArtifactTarget_UEBACodec.BaboonDomainVersion
    }
    public static readonly BaboonDomainIdentifier = 'ori.api'
    public baboonDomainIdentifier() {
        return ArtifactTarget_UEBACodec.BaboonDomainIdentifier
    }
    public static readonly BaboonTypeIdentifier = 'ori.api/:#ArtifactTarget'
    public baboonTypeIdentifier() {
        return ArtifactTarget_UEBACodec.BaboonTypeIdentifier
    }

    public static lazyInstance = new Lazy(() => new ArtifactTarget_UEBACodec())
    public static get instance(): ArtifactTarget_UEBACodec {
        return ArtifactTarget_UEBACodec.lazyInstance.value
    }
}