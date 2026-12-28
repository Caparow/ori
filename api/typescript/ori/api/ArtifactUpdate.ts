import {type BaboonGeneratedLatest} from '../../BaboonSharedRuntime'
import {BaboonBinReader, BaboonBinWriter, BaboonCodecContext, BaboonDecoderFailure, BaboonEncoderFailure, BaboonInt64, BinTools, Lazy} from '../../BaboonSharedRuntime'

export class ArtifactUpdate implements BaboonGeneratedLatest {
    private readonly _task: string | undefined;
    private readonly _name: string;
    private readonly _ifRevision: bigint;
    private readonly _newName: string;

    constructor(task: string | undefined, name: string, ifRevision: bigint, newName: string) {
        this._task = task
        this._name = name
        this._ifRevision = ifRevision
        this._newName = newName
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
    public get newName(): string {
        return this._newName;
    }

    public toJSON(): Record<string, unknown> {
        return {
            task: this._task !== undefined ? this._task : undefined,
            name: this._name,
            ifRevision: this._ifRevision,
            newName: this._newName
        };
    }

    public with(overrides: {task?: string | undefined; name?: string; ifRevision?: bigint; newName?: string}): ArtifactUpdate {
        return new ArtifactUpdate(
            'task' in overrides ? overrides.task! : this._task,
            'name' in overrides ? overrides.name! : this._name,
            'ifRevision' in overrides ? overrides.ifRevision! : this._ifRevision,
            'newName' in overrides ? overrides.newName! : this._newName
        );
    }

    public static fromPlain(obj: {task: string | undefined; name: string; ifRevision: bigint; newName: string}): ArtifactUpdate {
        return new ArtifactUpdate(
            obj.task,
            obj.name,
            obj.ifRevision,
            obj.newName
        );
    }

    public static readonly BaboonDomainVersion = '1.0.0'
    public baboonDomainVersion() {
        return ArtifactUpdate.BaboonDomainVersion
    }
    public static readonly BaboonDomainIdentifier = 'ori.api'
    public baboonDomainIdentifier() {
        return ArtifactUpdate.BaboonDomainIdentifier
    }
    public static readonly BaboonTypeIdentifier = 'ori.api/:#ArtifactUpdate'
    public baboonTypeIdentifier() {
        return ArtifactUpdate.BaboonTypeIdentifier
    }
    public static readonly BaboonSameInVersions = ["1.0.0"]
    public baboonSameInVersions() {
        return ArtifactUpdate.BaboonSameInVersions
    }
    public static readonly BaboonForwardReadable: { readonly [version: string]: string } = { "1.0.0": "identical" }
    public baboonForwardReadable() {
        return ArtifactUpdate.BaboonForwardReadable
    }
    public static readonly BaboonMinReaderVersions: { readonly [tier: string]: string } = { "json-additive": "1.0.0", "prefix-compact": "1.0.0", "prefix-any-mode": "1.0.0", "identical": "1.0.0" }
    public baboonMinReaderVersions() {
        return ArtifactUpdate.BaboonMinReaderVersions
    }
    public static jsonCodec(): ArtifactUpdate_JsonCodec {
        return ArtifactUpdate_JsonCodec.instance
    }
    public static binCodec(): ArtifactUpdate_UEBACodec {
        return ArtifactUpdate_UEBACodec.instance
    }
}

export class ArtifactUpdate_JsonCodec {
    public encode(ctx: BaboonCodecContext, value: ArtifactUpdate): unknown {
        if (this !== ArtifactUpdate_JsonCodec.lazyInstance.value) {
          return ArtifactUpdate_JsonCodec.lazyInstance.value.encode(ctx, value)
        }
    
        return {
            "task": value.task === undefined ? null : value.task,
            "name": value.name,
            "ifRevision": value.ifRevision.toString(),
            "newName": value.newName,
        }
    }
    public decode(ctx: BaboonCodecContext, json: unknown): ArtifactUpdate {
        if (this !== ArtifactUpdate_JsonCodec .lazyInstance.value) {
            return ArtifactUpdate_JsonCodec.lazyInstance.value.decode(ctx, json)
        }
    
        const obj = json as Record<string, unknown>;
        return new ArtifactUpdate (
            obj["task"] === undefined || obj["task"] === null ? undefined : obj["task"] === undefined || obj["task"] === null ? undefined : obj["task"] as string,
            obj["name"] as string,
            BaboonInt64.read(obj["ifRevision"], "i64/u64"),
            obj["newName"] as string,
        )
    }

    public static readonly BaboonDomainVersion = '1.0.0'
    public baboonDomainVersion() {
        return ArtifactUpdate_JsonCodec.BaboonDomainVersion
    }
    public static readonly BaboonDomainIdentifier = 'ori.api'
    public baboonDomainIdentifier() {
        return ArtifactUpdate_JsonCodec.BaboonDomainIdentifier
    }
    public static readonly BaboonTypeIdentifier = 'ori.api/:#ArtifactUpdate'
    public baboonTypeIdentifier() {
        return ArtifactUpdate_JsonCodec.BaboonTypeIdentifier
    }

    public static lazyInstance = new Lazy(() => new ArtifactUpdate_JsonCodec())
    public static get instance(): ArtifactUpdate_JsonCodec {
        return ArtifactUpdate_JsonCodec.lazyInstance.value
    }
}

export class ArtifactUpdate_UEBACodec {
    public encode(ctx: BaboonCodecContext, value: ArtifactUpdate, writer: BaboonBinWriter): void {
        if (this !== ArtifactUpdate_UEBACodec.lazyInstance.value) {
            ArtifactUpdate_UEBACodec.lazyInstance.value.encode(ctx, value, writer); return;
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
            {
                const before = buffer.position();
                if (before > 2147483647) throw new BaboonEncoderFailure("UEBA index offset exceeds i32");
            BinTools.writeI32(writer, before);
                BinTools.writeString(buffer, value.newName);
                const after = buffer.position();
                const length = after - before;
                if (!(length >= 1)) throw new BaboonEncoderFailure("Invalid UEBA field length: " + length);
                if (!(length <= 2147483647)) throw new BaboonEncoderFailure("Invalid UEBA field length: " + length);
                BinTools.writeI32(writer, length);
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
            BinTools.writeString(writer, value.newName);
        }
    }
    
    public decode(ctx: BaboonCodecContext, reader: BaboonBinReader): ArtifactUpdate {
        if (this !== ArtifactUpdate_UEBACodec .lazyInstance.value) {
            return ArtifactUpdate_UEBACodec.lazyInstance.value.decode(ctx, reader)
        }
    
        const indexCount = BinTools.consumeIndex(reader, 3);
        if (ctx.useIndices && indexCount !== 3) throw new BaboonDecoderFailure("Unexpected UEBA index count: " + indexCount);
        const task = (BinTools.readByte(reader) === 0 ? undefined : BinTools.readString(reader));
        const name = BinTools.readString(reader);
        const ifRevision = BinTools.readI64(reader);
        const newName = BinTools.readString(reader);
        return new ArtifactUpdate(
            task,
            name,
            ifRevision,
            newName,
        );
    }

    public static readonly BaboonDomainVersion = '1.0.0'
    public baboonDomainVersion() {
        return ArtifactUpdate_UEBACodec.BaboonDomainVersion
    }
    public static readonly BaboonDomainIdentifier = 'ori.api'
    public baboonDomainIdentifier() {
        return ArtifactUpdate_UEBACodec.BaboonDomainIdentifier
    }
    public static readonly BaboonTypeIdentifier = 'ori.api/:#ArtifactUpdate'
    public baboonTypeIdentifier() {
        return ArtifactUpdate_UEBACodec.BaboonTypeIdentifier
    }

    public static lazyInstance = new Lazy(() => new ArtifactUpdate_UEBACodec())
    public static get instance(): ArtifactUpdate_UEBACodec {
        return ArtifactUpdate_UEBACodec.lazyInstance.value
    }
}