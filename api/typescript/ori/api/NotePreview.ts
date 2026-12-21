import {type BaboonGeneratedLatest} from '../../BaboonSharedRuntime'
import {BaboonBinReader, BaboonBinWriter, BaboonCodecContext, BaboonDecoderFailure, BaboonEncoderFailure, BaboonInt64, BinTools, Lazy} from '../../BaboonSharedRuntime'
import {TaskNote, TaskNote_JsonCodec, TaskNote_UEBACodec} from './TaskNote'

export class NotePreview implements BaboonGeneratedLatest {
    private readonly _total: bigint;
    private readonly _items: Array<TaskNote>;

    constructor(total: bigint, items: Array<TaskNote>) {
        this._total = total
        this._items = items
    }

    public get total(): bigint {
        return this._total;
    }
    public get items(): Array<TaskNote> {
        return this._items;
    }

    public toJSON(): Record<string, unknown> {
        return {
            total: this._total,
            items: this._items
        };
    }

    public with(overrides: {total?: bigint; items?: Array<TaskNote>}): NotePreview {
        return new NotePreview(
            'total' in overrides ? overrides.total! : this._total,
            'items' in overrides ? overrides.items! : this._items
        );
    }

    public static fromPlain(obj: {total: bigint; items: Array<TaskNote>}): NotePreview {
        return new NotePreview(
            obj.total,
            obj.items
        );
    }

    public static readonly BaboonDomainVersion = '1.0.0'
    public baboonDomainVersion() {
        return NotePreview.BaboonDomainVersion
    }
    public static readonly BaboonDomainIdentifier = 'ori.api'
    public baboonDomainIdentifier() {
        return NotePreview.BaboonDomainIdentifier
    }
    public static readonly BaboonTypeIdentifier = 'ori.api/:#NotePreview'
    public baboonTypeIdentifier() {
        return NotePreview.BaboonTypeIdentifier
    }
    public static readonly BaboonSameInVersions = ["1.0.0"]
    public baboonSameInVersions() {
        return NotePreview.BaboonSameInVersions
    }
    public static readonly BaboonForwardReadable: { readonly [version: string]: string } = { "1.0.0": "identical" }
    public baboonForwardReadable() {
        return NotePreview.BaboonForwardReadable
    }
    public static readonly BaboonMinReaderVersions: { readonly [tier: string]: string } = { "json-additive": "1.0.0", "prefix-compact": "1.0.0", "prefix-any-mode": "1.0.0", "identical": "1.0.0" }
    public baboonMinReaderVersions() {
        return NotePreview.BaboonMinReaderVersions
    }
    public static jsonCodec(): NotePreview_JsonCodec {
        return NotePreview_JsonCodec.instance
    }
    public static binCodec(): NotePreview_UEBACodec {
        return NotePreview_UEBACodec.instance
    }
}

export class NotePreview_JsonCodec {
    public encode(ctx: BaboonCodecContext, value: NotePreview): unknown {
        if (this !== NotePreview_JsonCodec.lazyInstance.value) {
          return NotePreview_JsonCodec.lazyInstance.value.encode(ctx, value)
        }
    
        return {
            "total": value.total.toString(),
            "items": Array.from(value.items).map(item => TaskNote_JsonCodec.instance.encode(BaboonCodecContext.Default, item)),
        }
    }
    public decode(ctx: BaboonCodecContext, json: unknown): NotePreview {
        if (this !== NotePreview_JsonCodec .lazyInstance.value) {
            return NotePreview_JsonCodec.lazyInstance.value.decode(ctx, json)
        }
    
        const obj = json as Record<string, unknown>;
        return new NotePreview (
            BaboonInt64.read(obj["total"], "i64/u64"),
            (obj["items"] as unknown[]).map(item => TaskNote_JsonCodec.instance.decode(BaboonCodecContext.Default, item)),
        )
    }

    public static readonly BaboonDomainVersion = '1.0.0'
    public baboonDomainVersion() {
        return NotePreview_JsonCodec.BaboonDomainVersion
    }
    public static readonly BaboonDomainIdentifier = 'ori.api'
    public baboonDomainIdentifier() {
        return NotePreview_JsonCodec.BaboonDomainIdentifier
    }
    public static readonly BaboonTypeIdentifier = 'ori.api/:#NotePreview'
    public baboonTypeIdentifier() {
        return NotePreview_JsonCodec.BaboonTypeIdentifier
    }

    public static lazyInstance = new Lazy(() => new NotePreview_JsonCodec())
    public static get instance(): NotePreview_JsonCodec {
        return NotePreview_JsonCodec.lazyInstance.value
    }
}

export class NotePreview_UEBACodec {
    public encode(ctx: BaboonCodecContext, value: NotePreview, writer: BaboonBinWriter): void {
        if (this !== NotePreview_UEBACodec.lazyInstance.value) {
            NotePreview_UEBACodec.lazyInstance.value.encode(ctx, value, writer); return;
        }
    
        if (ctx.useIndices) {
            BinTools.writeByte(writer, 0x01);
            const buffer = new BaboonBinWriter();
            {
                const before = buffer.position();
                
                BinTools.writeI64(buffer, value.total);
                const after = buffer.position();
                const length = after - before;
                if (!(length === 8)) throw new BaboonEncoderFailure("Invalid UEBA field length: " + length);
                
            }
            {
                const before = buffer.position();
                if (before > 2147483647) throw new BaboonEncoderFailure("UEBA index offset exceeds i32");
            BinTools.writeI32(writer, before);
                BinTools.writeI32(buffer, Array.from(value.items).length);
            for (const item of value.items) {
                TaskNote_UEBACodec.instance.encode(ctx, item, buffer);
            }
                const after = buffer.position();
                const length = after - before;
                if (!(length >= 1)) throw new BaboonEncoderFailure("Invalid UEBA field length: " + length);
                if (!(length <= 2147483647)) throw new BaboonEncoderFailure("Invalid UEBA field length: " + length);
                BinTools.writeI32(writer, length);
            }
            writer.writeAll(buffer.toBytes());
        } else {
            BinTools.writeByte(writer, 0x00)
            BinTools.writeI64(writer, value.total);
            BinTools.writeI32(writer, Array.from(value.items).length);
            for (const item of value.items) {
                TaskNote_UEBACodec.instance.encode(ctx, item, writer);
            }
        }
    }
    
    public decode(ctx: BaboonCodecContext, reader: BaboonBinReader): NotePreview {
        if (this !== NotePreview_UEBACodec .lazyInstance.value) {
            return NotePreview_UEBACodec.lazyInstance.value.decode(ctx, reader)
        }
    
        const indexCount = BinTools.consumeIndex(reader, 1);
        if (ctx.useIndices && indexCount !== 1) throw new BaboonDecoderFailure("Unexpected UEBA index count: " + indexCount);
        const total = BinTools.readI64(reader);
        const items = Array.from({ length: BinTools.readI32(reader) }, () => TaskNote_UEBACodec.instance.decode(ctx, reader));
        return new NotePreview(
            total,
            items,
        );
    }

    public static readonly BaboonDomainVersion = '1.0.0'
    public baboonDomainVersion() {
        return NotePreview_UEBACodec.BaboonDomainVersion
    }
    public static readonly BaboonDomainIdentifier = 'ori.api'
    public baboonDomainIdentifier() {
        return NotePreview_UEBACodec.BaboonDomainIdentifier
    }
    public static readonly BaboonTypeIdentifier = 'ori.api/:#NotePreview'
    public baboonTypeIdentifier() {
        return NotePreview_UEBACodec.BaboonTypeIdentifier
    }

    public static lazyInstance = new Lazy(() => new NotePreview_UEBACodec())
    public static get instance(): NotePreview_UEBACodec {
        return NotePreview_UEBACodec.lazyInstance.value
    }
}