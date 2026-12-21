import {type BaboonGeneratedLatest} from '../../BaboonSharedRuntime'
import {BaboonBinReader, BaboonBinWriter, BaboonCodecContext, BaboonDecoderFailure, BaboonEncoderFailure, BinTools, Lazy} from '../../BaboonSharedRuntime'

export class TaskRef implements BaboonGeneratedLatest {
    private readonly _id: string;
    private readonly _title: string;

    constructor(id: string, title: string) {
        this._id = id
        this._title = title
    }

    public get id(): string {
        return this._id;
    }
    public get title(): string {
        return this._title;
    }

    public toJSON(): Record<string, unknown> {
        return {
            id: this._id,
            title: this._title
        };
    }

    public with(overrides: {id?: string; title?: string}): TaskRef {
        return new TaskRef(
            'id' in overrides ? overrides.id! : this._id,
            'title' in overrides ? overrides.title! : this._title
        );
    }

    public static fromPlain(obj: {id: string; title: string}): TaskRef {
        return new TaskRef(
            obj.id,
            obj.title
        );
    }

    public static readonly BaboonDomainVersion = '1.0.0'
    public baboonDomainVersion() {
        return TaskRef.BaboonDomainVersion
    }
    public static readonly BaboonDomainIdentifier = 'ori.api'
    public baboonDomainIdentifier() {
        return TaskRef.BaboonDomainIdentifier
    }
    public static readonly BaboonTypeIdentifier = 'ori.api/:#TaskRef'
    public baboonTypeIdentifier() {
        return TaskRef.BaboonTypeIdentifier
    }
    public static readonly BaboonSameInVersions = ["1.0.0"]
    public baboonSameInVersions() {
        return TaskRef.BaboonSameInVersions
    }
    public static readonly BaboonForwardReadable: { readonly [version: string]: string } = { "1.0.0": "identical" }
    public baboonForwardReadable() {
        return TaskRef.BaboonForwardReadable
    }
    public static readonly BaboonMinReaderVersions: { readonly [tier: string]: string } = { "json-additive": "1.0.0", "prefix-compact": "1.0.0", "prefix-any-mode": "1.0.0", "identical": "1.0.0" }
    public baboonMinReaderVersions() {
        return TaskRef.BaboonMinReaderVersions
    }
    public static jsonCodec(): TaskRef_JsonCodec {
        return TaskRef_JsonCodec.instance
    }
    public static binCodec(): TaskRef_UEBACodec {
        return TaskRef_UEBACodec.instance
    }
}

export class TaskRef_JsonCodec {
    public encode(ctx: BaboonCodecContext, value: TaskRef): unknown {
        if (this !== TaskRef_JsonCodec.lazyInstance.value) {
          return TaskRef_JsonCodec.lazyInstance.value.encode(ctx, value)
        }
    
        return {
            "id": value.id,
            "title": value.title,
        }
    }
    public decode(ctx: BaboonCodecContext, json: unknown): TaskRef {
        if (this !== TaskRef_JsonCodec .lazyInstance.value) {
            return TaskRef_JsonCodec.lazyInstance.value.decode(ctx, json)
        }
    
        const obj = json as Record<string, unknown>;
        return new TaskRef (
            obj["id"] as string,
            obj["title"] as string,
        )
    }

    public static readonly BaboonDomainVersion = '1.0.0'
    public baboonDomainVersion() {
        return TaskRef_JsonCodec.BaboonDomainVersion
    }
    public static readonly BaboonDomainIdentifier = 'ori.api'
    public baboonDomainIdentifier() {
        return TaskRef_JsonCodec.BaboonDomainIdentifier
    }
    public static readonly BaboonTypeIdentifier = 'ori.api/:#TaskRef'
    public baboonTypeIdentifier() {
        return TaskRef_JsonCodec.BaboonTypeIdentifier
    }

    public static lazyInstance = new Lazy(() => new TaskRef_JsonCodec())
    public static get instance(): TaskRef_JsonCodec {
        return TaskRef_JsonCodec.lazyInstance.value
    }
}

export class TaskRef_UEBACodec {
    public encode(ctx: BaboonCodecContext, value: TaskRef, writer: BaboonBinWriter): void {
        if (this !== TaskRef_UEBACodec.lazyInstance.value) {
            TaskRef_UEBACodec.lazyInstance.value.encode(ctx, value, writer); return;
        }
    
        if (ctx.useIndices) {
            BinTools.writeByte(writer, 0x01);
            const buffer = new BaboonBinWriter();
            {
                const before = buffer.position();
                if (before > 2147483647) throw new BaboonEncoderFailure("UEBA index offset exceeds i32");
            BinTools.writeI32(writer, before);
                BinTools.writeString(buffer, value.id);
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
                BinTools.writeString(buffer, value.title);
                const after = buffer.position();
                const length = after - before;
                if (!(length >= 1)) throw new BaboonEncoderFailure("Invalid UEBA field length: " + length);
                if (!(length <= 2147483647)) throw new BaboonEncoderFailure("Invalid UEBA field length: " + length);
                BinTools.writeI32(writer, length);
            }
            writer.writeAll(buffer.toBytes());
        } else {
            BinTools.writeByte(writer, 0x00)
            BinTools.writeString(writer, value.id);
            BinTools.writeString(writer, value.title);
        }
    }
    
    public decode(ctx: BaboonCodecContext, reader: BaboonBinReader): TaskRef {
        if (this !== TaskRef_UEBACodec .lazyInstance.value) {
            return TaskRef_UEBACodec.lazyInstance.value.decode(ctx, reader)
        }
    
        const indexCount = BinTools.consumeIndex(reader, 2);
        if (ctx.useIndices && indexCount !== 2) throw new BaboonDecoderFailure("Unexpected UEBA index count: " + indexCount);
        const id = BinTools.readString(reader);
        const title = BinTools.readString(reader);
        return new TaskRef(
            id,
            title,
        );
    }

    public static readonly BaboonDomainVersion = '1.0.0'
    public baboonDomainVersion() {
        return TaskRef_UEBACodec.BaboonDomainVersion
    }
    public static readonly BaboonDomainIdentifier = 'ori.api'
    public baboonDomainIdentifier() {
        return TaskRef_UEBACodec.BaboonDomainIdentifier
    }
    public static readonly BaboonTypeIdentifier = 'ori.api/:#TaskRef'
    public baboonTypeIdentifier() {
        return TaskRef_UEBACodec.BaboonTypeIdentifier
    }

    public static lazyInstance = new Lazy(() => new TaskRef_UEBACodec())
    public static get instance(): TaskRef_UEBACodec {
        return TaskRef_UEBACodec.lazyInstance.value
    }
}