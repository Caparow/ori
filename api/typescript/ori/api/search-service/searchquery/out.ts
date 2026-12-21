import {type BaboonGeneratedLatest} from '../../../../BaboonSharedRuntime'
import {BaboonBinReader, BaboonBinWriter, BaboonCodecContext, BaboonDecoderFailure, BaboonEncoderFailure, BaboonInt64, BinTools, Lazy} from '../../../../BaboonSharedRuntime'
import {Coverage, Coverage_JsonCodec, Coverage_UEBACodec} from '../../Coverage'
import {SearchHit, SearchHit_JsonCodec, SearchHit_UEBACodec} from '../../SearchHit'

export class Out implements BaboonGeneratedLatest {
    private readonly _items: Array<SearchHit>;
    private readonly _partial: boolean;
    private readonly _unavailableCount: bigint;
    private readonly _coverage: Array<Coverage> | undefined;
    private readonly _lexicalMatches: bigint | undefined;
    private readonly _nextCursor: string | undefined;

    constructor(items: Array<SearchHit>, partial: boolean, unavailableCount: bigint, coverage: Array<Coverage> | undefined, lexicalMatches: bigint | undefined, nextCursor: string | undefined) {
        this._items = items
        this._partial = partial
        this._unavailableCount = unavailableCount
        this._coverage = coverage
        this._lexicalMatches = lexicalMatches
        this._nextCursor = nextCursor
    }

    public get items(): Array<SearchHit> {
        return this._items;
    }
    public get partial(): boolean {
        return this._partial;
    }
    public get unavailableCount(): bigint {
        return this._unavailableCount;
    }
    public get coverage(): Array<Coverage> | undefined {
        return this._coverage;
    }
    public get lexicalMatches(): bigint | undefined {
        return this._lexicalMatches;
    }
    public get nextCursor(): string | undefined {
        return this._nextCursor;
    }

    public toJSON(): Record<string, unknown> {
        return {
            items: this._items,
            partial: this._partial,
            unavailableCount: this._unavailableCount,
            coverage: this._coverage !== undefined ? this._coverage : undefined,
            lexicalMatches: this._lexicalMatches !== undefined ? this._lexicalMatches : undefined,
            nextCursor: this._nextCursor !== undefined ? this._nextCursor : undefined
        };
    }

    public with(overrides: {items?: Array<SearchHit>; partial?: boolean; unavailableCount?: bigint; coverage?: Array<Coverage> | undefined; lexicalMatches?: bigint | undefined; nextCursor?: string | undefined}): Out {
        return new Out(
            'items' in overrides ? overrides.items! : this._items,
            'partial' in overrides ? overrides.partial! : this._partial,
            'unavailableCount' in overrides ? overrides.unavailableCount! : this._unavailableCount,
            'coverage' in overrides ? overrides.coverage! : this._coverage,
            'lexicalMatches' in overrides ? overrides.lexicalMatches! : this._lexicalMatches,
            'nextCursor' in overrides ? overrides.nextCursor! : this._nextCursor
        );
    }

    public static fromPlain(obj: {items: Array<SearchHit>; partial: boolean; unavailableCount: bigint; coverage: Array<Coverage> | undefined; lexicalMatches: bigint | undefined; nextCursor: string | undefined}): Out {
        return new Out(
            obj.items,
            obj.partial,
            obj.unavailableCount,
            obj.coverage,
            obj.lexicalMatches,
            obj.nextCursor
        );
    }

    public static readonly BaboonDomainVersion = '1.0.0'
    public baboonDomainVersion() {
        return Out.BaboonDomainVersion
    }
    public static readonly BaboonDomainIdentifier = 'ori.api'
    public baboonDomainIdentifier() {
        return Out.BaboonDomainIdentifier
    }
    public static readonly BaboonTypeIdentifier = 'ori.api/SearchService/searchQuery#out'
    public baboonTypeIdentifier() {
        return Out.BaboonTypeIdentifier
    }
    public static readonly BaboonSameInVersions = ["1.0.0"]
    public baboonSameInVersions() {
        return Out.BaboonSameInVersions
    }
    public static readonly BaboonForwardReadable: { readonly [version: string]: string } = { "1.0.0": "identical" }
    public baboonForwardReadable() {
        return Out.BaboonForwardReadable
    }
    public static readonly BaboonMinReaderVersions: { readonly [tier: string]: string } = { "json-additive": "1.0.0", "prefix-compact": "1.0.0", "prefix-any-mode": "1.0.0", "identical": "1.0.0" }
    public baboonMinReaderVersions() {
        return Out.BaboonMinReaderVersions
    }
    public static jsonCodec(): Out_JsonCodec {
        return Out_JsonCodec.instance
    }
    public static binCodec(): Out_UEBACodec {
        return Out_UEBACodec.instance
    }
}

export class Out_JsonCodec {
    public encode(ctx: BaboonCodecContext, value: Out): unknown {
        if (this !== Out_JsonCodec.lazyInstance.value) {
          return Out_JsonCodec.lazyInstance.value.encode(ctx, value)
        }
    
        return {
            "items": Array.from(value.items).map(item => SearchHit_JsonCodec.instance.encode(BaboonCodecContext.Default, item)),
            "partial": value.partial,
            "unavailableCount": value.unavailableCount.toString(),
            "coverage": value.coverage === undefined ? null : Array.from(value.coverage).map(item => Coverage_JsonCodec.instance.encode(BaboonCodecContext.Default, item)),
            "lexicalMatches": value.lexicalMatches === undefined ? null : value.lexicalMatches.toString(),
            "nextCursor": value.nextCursor === undefined ? null : value.nextCursor,
        }
    }
    public decode(ctx: BaboonCodecContext, json: unknown): Out {
        if (this !== Out_JsonCodec .lazyInstance.value) {
            return Out_JsonCodec.lazyInstance.value.decode(ctx, json)
        }
    
        const obj = json as Record<string, unknown>;
        return new Out (
            (obj["items"] as unknown[]).map(item => SearchHit_JsonCodec.instance.decode(BaboonCodecContext.Default, item)),
            obj["partial"] as boolean,
            BaboonInt64.read(obj["unavailableCount"], "i64/u64"),
            obj["coverage"] === undefined || obj["coverage"] === null ? undefined : obj["coverage"] === undefined || obj["coverage"] === null ? undefined : (obj["coverage"] as unknown[]).map(item => Coverage_JsonCodec.instance.decode(BaboonCodecContext.Default, item)),
            obj["lexicalMatches"] === undefined || obj["lexicalMatches"] === null ? undefined : obj["lexicalMatches"] === undefined || obj["lexicalMatches"] === null ? undefined : BaboonInt64.read(obj["lexicalMatches"], "i64/u64"),
            obj["nextCursor"] === undefined || obj["nextCursor"] === null ? undefined : obj["nextCursor"] === undefined || obj["nextCursor"] === null ? undefined : obj["nextCursor"] as string,
        )
    }

    public static readonly BaboonDomainVersion = '1.0.0'
    public baboonDomainVersion() {
        return Out_JsonCodec.BaboonDomainVersion
    }
    public static readonly BaboonDomainIdentifier = 'ori.api'
    public baboonDomainIdentifier() {
        return Out_JsonCodec.BaboonDomainIdentifier
    }
    public static readonly BaboonTypeIdentifier = 'ori.api/SearchService/searchQuery#out'
    public baboonTypeIdentifier() {
        return Out_JsonCodec.BaboonTypeIdentifier
    }

    public static lazyInstance = new Lazy(() => new Out_JsonCodec())
    public static get instance(): Out_JsonCodec {
        return Out_JsonCodec.lazyInstance.value
    }
}

export class Out_UEBACodec {
    public encode(ctx: BaboonCodecContext, value: Out, writer: BaboonBinWriter): void {
        if (this !== Out_UEBACodec.lazyInstance.value) {
            Out_UEBACodec.lazyInstance.value.encode(ctx, value, writer); return;
        }
    
        if (ctx.useIndices) {
            BinTools.writeByte(writer, 0x01);
            const buffer = new BaboonBinWriter();
            {
                const before = buffer.position();
                if (before > 2147483647) throw new BaboonEncoderFailure("UEBA index offset exceeds i32");
            BinTools.writeI32(writer, before);
                BinTools.writeI32(buffer, Array.from(value.items).length);
            for (const item of value.items) {
                SearchHit_UEBACodec.instance.encode(ctx, item, buffer);
            }
                const after = buffer.position();
                const length = after - before;
                if (!(length >= 1)) throw new BaboonEncoderFailure("Invalid UEBA field length: " + length);
                if (!(length <= 2147483647)) throw new BaboonEncoderFailure("Invalid UEBA field length: " + length);
                BinTools.writeI32(writer, length);
            }
            {
                const before = buffer.position();
                
                BinTools.writeBool(buffer, value.partial);
                const after = buffer.position();
                const length = after - before;
                if (!(length === 1)) throw new BaboonEncoderFailure("Invalid UEBA field length: " + length);
                
            }
            {
                const before = buffer.position();
                
                BinTools.writeI64(buffer, value.unavailableCount);
                const after = buffer.position();
                const length = after - before;
                if (!(length === 8)) throw new BaboonEncoderFailure("Invalid UEBA field length: " + length);
                
            }
            {
                const before = buffer.position();
                if (before > 2147483647) throw new BaboonEncoderFailure("UEBA index offset exceeds i32");
            BinTools.writeI32(writer, before);
                if (value.coverage === undefined) {
                BinTools.writeByte(buffer, 0);
            } else {
                BinTools.writeByte(buffer, 1);
                BinTools.writeI32(buffer, Array.from(value.coverage).length);
                for (const item of value.coverage) {
                    Coverage_UEBACodec.instance.encode(ctx, item, buffer);
                }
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
                if (value.lexicalMatches === undefined) {
                BinTools.writeByte(buffer, 0);
            } else {
                BinTools.writeByte(buffer, 1);
                BinTools.writeI64(buffer, value.lexicalMatches);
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
                if (value.nextCursor === undefined) {
                BinTools.writeByte(buffer, 0);
            } else {
                BinTools.writeByte(buffer, 1);
                BinTools.writeString(buffer, value.nextCursor);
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
            BinTools.writeI32(writer, Array.from(value.items).length);
            for (const item of value.items) {
                SearchHit_UEBACodec.instance.encode(ctx, item, writer);
            }
            BinTools.writeBool(writer, value.partial);
            BinTools.writeI64(writer, value.unavailableCount);
            if (value.coverage === undefined) {
                BinTools.writeByte(writer, 0);
            } else {
                BinTools.writeByte(writer, 1);
                BinTools.writeI32(writer, Array.from(value.coverage).length);
                for (const item of value.coverage) {
                    Coverage_UEBACodec.instance.encode(ctx, item, writer);
                }
            }
            if (value.lexicalMatches === undefined) {
                BinTools.writeByte(writer, 0);
            } else {
                BinTools.writeByte(writer, 1);
                BinTools.writeI64(writer, value.lexicalMatches);
            }
            if (value.nextCursor === undefined) {
                BinTools.writeByte(writer, 0);
            } else {
                BinTools.writeByte(writer, 1);
                BinTools.writeString(writer, value.nextCursor);
            }
        }
    }
    
    public decode(ctx: BaboonCodecContext, reader: BaboonBinReader): Out {
        if (this !== Out_UEBACodec .lazyInstance.value) {
            return Out_UEBACodec.lazyInstance.value.decode(ctx, reader)
        }
    
        const indexCount = BinTools.consumeIndex(reader, 4);
        if (ctx.useIndices && indexCount !== 4) throw new BaboonDecoderFailure("Unexpected UEBA index count: " + indexCount);
        const items = Array.from({ length: BinTools.readI32(reader) }, () => SearchHit_UEBACodec.instance.decode(ctx, reader));
        const partial = BinTools.readBool(reader);
        const unavailableCount = BinTools.readI64(reader);
        const coverage = (BinTools.readByte(reader) === 0 ? undefined : Array.from({ length: BinTools.readI32(reader) }, () => Coverage_UEBACodec.instance.decode(ctx, reader)));
        const lexicalMatches = (BinTools.readByte(reader) === 0 ? undefined : BinTools.readI64(reader));
        const nextCursor = (BinTools.readByte(reader) === 0 ? undefined : BinTools.readString(reader));
        return new Out(
            items,
            partial,
            unavailableCount,
            coverage,
            lexicalMatches,
            nextCursor,
        );
    }

    public static readonly BaboonDomainVersion = '1.0.0'
    public baboonDomainVersion() {
        return Out_UEBACodec.BaboonDomainVersion
    }
    public static readonly BaboonDomainIdentifier = 'ori.api'
    public baboonDomainIdentifier() {
        return Out_UEBACodec.BaboonDomainIdentifier
    }
    public static readonly BaboonTypeIdentifier = 'ori.api/SearchService/searchQuery#out'
    public baboonTypeIdentifier() {
        return Out_UEBACodec.BaboonTypeIdentifier
    }

    public static lazyInstance = new Lazy(() => new Out_UEBACodec())
    public static get instance(): Out_UEBACodec {
        return Out_UEBACodec.lazyInstance.value
    }
}