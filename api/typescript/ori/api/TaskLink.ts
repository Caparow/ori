import {type BaboonGeneratedLatest} from '../../BaboonSharedRuntime'
import {BaboonBinReader, BaboonBinWriter, BaboonCodecContext, BaboonDecoderFailure, BaboonEncoderFailure, BinTools, Lazy} from '../../BaboonSharedRuntime'

export class TaskLink implements BaboonGeneratedLatest {
    private readonly _source: string;
    private readonly _target: string;
    private readonly _relation: string;

    constructor(source: string, target: string, relation: string) {
        this._source = source
        this._target = target
        this._relation = relation
    }

    public get source(): string {
        return this._source;
    }
    public get target(): string {
        return this._target;
    }
    public get relation(): string {
        return this._relation;
    }

    public toJSON(): Record<string, unknown> {
        return {
            source: this._source,
            target: this._target,
            relation: this._relation
        };
    }

    public with(overrides: {source?: string; target?: string; relation?: string}): TaskLink {
        return new TaskLink(
            'source' in overrides ? overrides.source! : this._source,
            'target' in overrides ? overrides.target! : this._target,
            'relation' in overrides ? overrides.relation! : this._relation
        );
    }

    public static fromPlain(obj: {source: string; target: string; relation: string}): TaskLink {
        return new TaskLink(
            obj.source,
            obj.target,
            obj.relation
        );
    }

    public static readonly BaboonDomainVersion = '1.0.0'
    public baboonDomainVersion() {
        return TaskLink.BaboonDomainVersion
    }
    public static readonly BaboonDomainIdentifier = 'ori.api'
    public baboonDomainIdentifier() {
        return TaskLink.BaboonDomainIdentifier
    }
    public static readonly BaboonTypeIdentifier = 'ori.api/:#TaskLink'
    public baboonTypeIdentifier() {
        return TaskLink.BaboonTypeIdentifier
    }
    public static readonly BaboonSameInVersions = ["1.0.0"]
    public baboonSameInVersions() {
        return TaskLink.BaboonSameInVersions
    }
    public static readonly BaboonForwardReadable: { readonly [version: string]: string } = { "1.0.0": "identical" }
    public baboonForwardReadable() {
        return TaskLink.BaboonForwardReadable
    }
    public static readonly BaboonMinReaderVersions: { readonly [tier: string]: string } = { "json-additive": "1.0.0", "prefix-compact": "1.0.0", "prefix-any-mode": "1.0.0", "identical": "1.0.0" }
    public baboonMinReaderVersions() {
        return TaskLink.BaboonMinReaderVersions
    }
    public static jsonCodec(): TaskLink_JsonCodec {
        return TaskLink_JsonCodec.instance
    }
    public static binCodec(): TaskLink_UEBACodec {
        return TaskLink_UEBACodec.instance
    }
}

export class TaskLink_JsonCodec {
    public encode(ctx: BaboonCodecContext, value: TaskLink): unknown {
        if (this !== TaskLink_JsonCodec.lazyInstance.value) {
          return TaskLink_JsonCodec.lazyInstance.value.encode(ctx, value)
        }
    
        return {
            "source": value.source,
            "target": value.target,
            "relation": value.relation,
        }
    }
    public decode(ctx: BaboonCodecContext, json: unknown): TaskLink {
        if (this !== TaskLink_JsonCodec .lazyInstance.value) {
            return TaskLink_JsonCodec.lazyInstance.value.decode(ctx, json)
        }
    
        const obj = json as Record<string, unknown>;
        return new TaskLink (
            obj["source"] as string,
            obj["target"] as string,
            obj["relation"] as string,
        )
    }

    public static readonly BaboonDomainVersion = '1.0.0'
    public baboonDomainVersion() {
        return TaskLink_JsonCodec.BaboonDomainVersion
    }
    public static readonly BaboonDomainIdentifier = 'ori.api'
    public baboonDomainIdentifier() {
        return TaskLink_JsonCodec.BaboonDomainIdentifier
    }
    public static readonly BaboonTypeIdentifier = 'ori.api/:#TaskLink'
    public baboonTypeIdentifier() {
        return TaskLink_JsonCodec.BaboonTypeIdentifier
    }

    public static lazyInstance = new Lazy(() => new TaskLink_JsonCodec())
    public static get instance(): TaskLink_JsonCodec {
        return TaskLink_JsonCodec.lazyInstance.value
    }
}

export class TaskLink_UEBACodec {
    public encode(ctx: BaboonCodecContext, value: TaskLink, writer: BaboonBinWriter): void {
        if (this !== TaskLink_UEBACodec.lazyInstance.value) {
            TaskLink_UEBACodec.lazyInstance.value.encode(ctx, value, writer); return;
        }
    
        if (ctx.useIndices) {
            BinTools.writeByte(writer, 0x01);
            const buffer = new BaboonBinWriter();
            {
                const before = buffer.position();
                if (before > 2147483647) throw new BaboonEncoderFailure("UEBA index offset exceeds i32");
            BinTools.writeI32(writer, before);
                BinTools.writeString(buffer, value.source);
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
                BinTools.writeString(buffer, value.target);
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
                BinTools.writeString(buffer, value.relation);
                const after = buffer.position();
                const length = after - before;
                if (!(length >= 1)) throw new BaboonEncoderFailure("Invalid UEBA field length: " + length);
                if (!(length <= 2147483647)) throw new BaboonEncoderFailure("Invalid UEBA field length: " + length);
                BinTools.writeI32(writer, length);
            }
            writer.writeAll(buffer.toBytes());
        } else {
            BinTools.writeByte(writer, 0x00)
            BinTools.writeString(writer, value.source);
            BinTools.writeString(writer, value.target);
            BinTools.writeString(writer, value.relation);
        }
    }
    
    public decode(ctx: BaboonCodecContext, reader: BaboonBinReader): TaskLink {
        if (this !== TaskLink_UEBACodec .lazyInstance.value) {
            return TaskLink_UEBACodec.lazyInstance.value.decode(ctx, reader)
        }
    
        const indexCount = BinTools.consumeIndex(reader, 3);
        if (ctx.useIndices && indexCount !== 3) throw new BaboonDecoderFailure("Unexpected UEBA index count: " + indexCount);
        const source = BinTools.readString(reader);
        const target = BinTools.readString(reader);
        const relation = BinTools.readString(reader);
        return new TaskLink(
            source,
            target,
            relation,
        );
    }

    public static readonly BaboonDomainVersion = '1.0.0'
    public baboonDomainVersion() {
        return TaskLink_UEBACodec.BaboonDomainVersion
    }
    public static readonly BaboonDomainIdentifier = 'ori.api'
    public baboonDomainIdentifier() {
        return TaskLink_UEBACodec.BaboonDomainIdentifier
    }
    public static readonly BaboonTypeIdentifier = 'ori.api/:#TaskLink'
    public baboonTypeIdentifier() {
        return TaskLink_UEBACodec.BaboonTypeIdentifier
    }

    public static lazyInstance = new Lazy(() => new TaskLink_UEBACodec())
    public static get instance(): TaskLink_UEBACodec {
        return TaskLink_UEBACodec.lazyInstance.value
    }
}