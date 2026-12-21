import {type BaboonGeneratedLatest} from '../../BaboonSharedRuntime'
import {BaboonBinReader, BaboonBinWriter, BaboonCodecContext, BaboonDecoderFailure, BaboonEncoderFailure, BaboonInt64, BinTools, Lazy} from '../../BaboonSharedRuntime'

export class Continuation implements BaboonGeneratedLatest {
    private readonly _field: string;
    private readonly _encoding: string | undefined;
    private readonly _offset: bigint;
    private readonly _total: bigint;
    private readonly _cursor: string;

    constructor(field: string, encoding: string | undefined, offset: bigint, total: bigint, cursor: string) {
        this._field = field
        this._encoding = encoding
        this._offset = offset
        this._total = total
        this._cursor = cursor
    }

    public get field(): string {
        return this._field;
    }
    public get encoding(): string | undefined {
        return this._encoding;
    }
    public get offset(): bigint {
        return this._offset;
    }
    public get total(): bigint {
        return this._total;
    }
    public get cursor(): string {
        return this._cursor;
    }

    public toJSON(): Record<string, unknown> {
        return {
            field: this._field,
            encoding: this._encoding !== undefined ? this._encoding : undefined,
            offset: this._offset,
            total: this._total,
            cursor: this._cursor
        };
    }

    public with(overrides: {field?: string; encoding?: string | undefined; offset?: bigint; total?: bigint; cursor?: string}): Continuation {
        return new Continuation(
            'field' in overrides ? overrides.field! : this._field,
            'encoding' in overrides ? overrides.encoding! : this._encoding,
            'offset' in overrides ? overrides.offset! : this._offset,
            'total' in overrides ? overrides.total! : this._total,
            'cursor' in overrides ? overrides.cursor! : this._cursor
        );
    }

    public static fromPlain(obj: {field: string; encoding: string | undefined; offset: bigint; total: bigint; cursor: string}): Continuation {
        return new Continuation(
            obj.field,
            obj.encoding,
            obj.offset,
            obj.total,
            obj.cursor
        );
    }

    public static readonly BaboonDomainVersion = '1.0.0'
    public baboonDomainVersion() {
        return Continuation.BaboonDomainVersion
    }
    public static readonly BaboonDomainIdentifier = 'ori.api'
    public baboonDomainIdentifier() {
        return Continuation.BaboonDomainIdentifier
    }
    public static readonly BaboonTypeIdentifier = 'ori.api/:#Continuation'
    public baboonTypeIdentifier() {
        return Continuation.BaboonTypeIdentifier
    }
    public static readonly BaboonSameInVersions = ["1.0.0"]
    public baboonSameInVersions() {
        return Continuation.BaboonSameInVersions
    }
    public static readonly BaboonForwardReadable: { readonly [version: string]: string } = { "1.0.0": "identical" }
    public baboonForwardReadable() {
        return Continuation.BaboonForwardReadable
    }
    public static readonly BaboonMinReaderVersions: { readonly [tier: string]: string } = { "json-additive": "1.0.0", "prefix-compact": "1.0.0", "prefix-any-mode": "1.0.0", "identical": "1.0.0" }
    public baboonMinReaderVersions() {
        return Continuation.BaboonMinReaderVersions
    }
    public static jsonCodec(): Continuation_JsonCodec {
        return Continuation_JsonCodec.instance
    }
    public static binCodec(): Continuation_UEBACodec {
        return Continuation_UEBACodec.instance
    }
}

export class Continuation_JsonCodec {
    public encode(ctx: BaboonCodecContext, value: Continuation): unknown {
        if (this !== Continuation_JsonCodec.lazyInstance.value) {
          return Continuation_JsonCodec.lazyInstance.value.encode(ctx, value)
        }
    
        return {
            "field": value.field,
            "encoding": value.encoding === undefined ? null : value.encoding,
            "offset": value.offset.toString(),
            "total": value.total.toString(),
            "cursor": value.cursor,
        }
    }
    public decode(ctx: BaboonCodecContext, json: unknown): Continuation {
        if (this !== Continuation_JsonCodec .lazyInstance.value) {
            return Continuation_JsonCodec.lazyInstance.value.decode(ctx, json)
        }
    
        const obj = json as Record<string, unknown>;
        return new Continuation (
            obj["field"] as string,
            obj["encoding"] === undefined || obj["encoding"] === null ? undefined : obj["encoding"] === undefined || obj["encoding"] === null ? undefined : obj["encoding"] as string,
            BaboonInt64.read(obj["offset"], "i64/u64"),
            BaboonInt64.read(obj["total"], "i64/u64"),
            obj["cursor"] as string,
        )
    }

    public static readonly BaboonDomainVersion = '1.0.0'
    public baboonDomainVersion() {
        return Continuation_JsonCodec.BaboonDomainVersion
    }
    public static readonly BaboonDomainIdentifier = 'ori.api'
    public baboonDomainIdentifier() {
        return Continuation_JsonCodec.BaboonDomainIdentifier
    }
    public static readonly BaboonTypeIdentifier = 'ori.api/:#Continuation'
    public baboonTypeIdentifier() {
        return Continuation_JsonCodec.BaboonTypeIdentifier
    }

    public static lazyInstance = new Lazy(() => new Continuation_JsonCodec())
    public static get instance(): Continuation_JsonCodec {
        return Continuation_JsonCodec.lazyInstance.value
    }
}

export class Continuation_UEBACodec {
    public encode(ctx: BaboonCodecContext, value: Continuation, writer: BaboonBinWriter): void {
        if (this !== Continuation_UEBACodec.lazyInstance.value) {
            Continuation_UEBACodec.lazyInstance.value.encode(ctx, value, writer); return;
        }
    
        if (ctx.useIndices) {
            BinTools.writeByte(writer, 0x01);
            const buffer = new BaboonBinWriter();
            {
                const before = buffer.position();
                if (before > 2147483647) throw new BaboonEncoderFailure("UEBA index offset exceeds i32");
            BinTools.writeI32(writer, before);
                BinTools.writeString(buffer, value.field);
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
                if (value.encoding === undefined) {
                BinTools.writeByte(buffer, 0);
            } else {
                BinTools.writeByte(buffer, 1);
                BinTools.writeString(buffer, value.encoding);
            }
                const after = buffer.position();
                const length = after - before;
                if (!(length >= 1)) throw new BaboonEncoderFailure("Invalid UEBA field length: " + length);
                if (!(length <= 2147483647)) throw new BaboonEncoderFailure("Invalid UEBA field length: " + length);
                BinTools.writeI32(writer, length);
            }
            {
                const before = buffer.position();
                
                BinTools.writeI64(buffer, value.offset);
                const after = buffer.position();
                const length = after - before;
                if (!(length === 8)) throw new BaboonEncoderFailure("Invalid UEBA field length: " + length);
                
            }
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
                BinTools.writeString(buffer, value.cursor);
                const after = buffer.position();
                const length = after - before;
                if (!(length >= 1)) throw new BaboonEncoderFailure("Invalid UEBA field length: " + length);
                if (!(length <= 2147483647)) throw new BaboonEncoderFailure("Invalid UEBA field length: " + length);
                BinTools.writeI32(writer, length);
            }
            writer.writeAll(buffer.toBytes());
        } else {
            BinTools.writeByte(writer, 0x00)
            BinTools.writeString(writer, value.field);
            if (value.encoding === undefined) {
                BinTools.writeByte(writer, 0);
            } else {
                BinTools.writeByte(writer, 1);
                BinTools.writeString(writer, value.encoding);
            }
            BinTools.writeI64(writer, value.offset);
            BinTools.writeI64(writer, value.total);
            BinTools.writeString(writer, value.cursor);
        }
    }
    
    public decode(ctx: BaboonCodecContext, reader: BaboonBinReader): Continuation {
        if (this !== Continuation_UEBACodec .lazyInstance.value) {
            return Continuation_UEBACodec.lazyInstance.value.decode(ctx, reader)
        }
    
        const indexCount = BinTools.consumeIndex(reader, 3);
        if (ctx.useIndices && indexCount !== 3) throw new BaboonDecoderFailure("Unexpected UEBA index count: " + indexCount);
        const field = BinTools.readString(reader);
        const encoding = (BinTools.readByte(reader) === 0 ? undefined : BinTools.readString(reader));
        const offset = BinTools.readI64(reader);
        const total = BinTools.readI64(reader);
        const cursor = BinTools.readString(reader);
        return new Continuation(
            field,
            encoding,
            offset,
            total,
            cursor,
        );
    }

    public static readonly BaboonDomainVersion = '1.0.0'
    public baboonDomainVersion() {
        return Continuation_UEBACodec.BaboonDomainVersion
    }
    public static readonly BaboonDomainIdentifier = 'ori.api'
    public baboonDomainIdentifier() {
        return Continuation_UEBACodec.BaboonDomainIdentifier
    }
    public static readonly BaboonTypeIdentifier = 'ori.api/:#Continuation'
    public baboonTypeIdentifier() {
        return Continuation_UEBACodec.BaboonTypeIdentifier
    }

    public static lazyInstance = new Lazy(() => new Continuation_UEBACodec())
    public static get instance(): Continuation_UEBACodec {
        return Continuation_UEBACodec.lazyInstance.value
    }
}