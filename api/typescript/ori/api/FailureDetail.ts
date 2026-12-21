import {type BaboonGeneratedLatest} from '../../BaboonSharedRuntime'
import {BaboonBinReader, BaboonBinWriter, BaboonCodecContext, BaboonDecoderFailure, BaboonEncoderFailure, BaboonInt64, BinTools, Lazy} from '../../BaboonSharedRuntime'
import {DatabaseHeader, DatabaseHeader_JsonCodec, DatabaseHeader_UEBACodec} from './DatabaseHeader'
import {PassReference, PassReference_JsonCodec, PassReference_UEBACodec} from './PassReference'

export class FailureDetail implements BaboonGeneratedLatest {
    private readonly _path: string | undefined;
    private readonly _role: string | undefined;
    private readonly _found: DatabaseHeader | undefined;
    private readonly _expected: DatabaseHeader | undefined;
    private readonly _currentRevision: bigint | undefined;
    private readonly _changedFields: Array<string> | undefined;
    private readonly _passes: Array<PassReference> | undefined;
    private readonly _total: bigint | undefined;

    constructor(path: string | undefined, role: string | undefined, found: DatabaseHeader | undefined, expected: DatabaseHeader | undefined, currentRevision: bigint | undefined, changedFields: Array<string> | undefined, passes: Array<PassReference> | undefined, total: bigint | undefined) {
        this._path = path
        this._role = role
        this._found = found
        this._expected = expected
        this._currentRevision = currentRevision
        this._changedFields = changedFields
        this._passes = passes
        this._total = total
    }

    public get path(): string | undefined {
        return this._path;
    }
    public get role(): string | undefined {
        return this._role;
    }
    public get found(): DatabaseHeader | undefined {
        return this._found;
    }
    public get expected(): DatabaseHeader | undefined {
        return this._expected;
    }
    public get currentRevision(): bigint | undefined {
        return this._currentRevision;
    }
    public get changedFields(): Array<string> | undefined {
        return this._changedFields;
    }
    public get passes(): Array<PassReference> | undefined {
        return this._passes;
    }
    public get total(): bigint | undefined {
        return this._total;
    }

    public toJSON(): Record<string, unknown> {
        return {
            path: this._path !== undefined ? this._path : undefined,
            role: this._role !== undefined ? this._role : undefined,
            found: this._found !== undefined ? this._found : undefined,
            expected: this._expected !== undefined ? this._expected : undefined,
            currentRevision: this._currentRevision !== undefined ? this._currentRevision : undefined,
            changedFields: this._changedFields !== undefined ? this._changedFields : undefined,
            passes: this._passes !== undefined ? this._passes : undefined,
            total: this._total !== undefined ? this._total : undefined
        };
    }

    public with(overrides: {path?: string | undefined; role?: string | undefined; found?: DatabaseHeader | undefined; expected?: DatabaseHeader | undefined; currentRevision?: bigint | undefined; changedFields?: Array<string> | undefined; passes?: Array<PassReference> | undefined; total?: bigint | undefined}): FailureDetail {
        return new FailureDetail(
            'path' in overrides ? overrides.path! : this._path,
            'role' in overrides ? overrides.role! : this._role,
            'found' in overrides ? overrides.found! : this._found,
            'expected' in overrides ? overrides.expected! : this._expected,
            'currentRevision' in overrides ? overrides.currentRevision! : this._currentRevision,
            'changedFields' in overrides ? overrides.changedFields! : this._changedFields,
            'passes' in overrides ? overrides.passes! : this._passes,
            'total' in overrides ? overrides.total! : this._total
        );
    }

    public static fromPlain(obj: {path: string | undefined; role: string | undefined; found: DatabaseHeader | undefined; expected: DatabaseHeader | undefined; currentRevision: bigint | undefined; changedFields: Array<string> | undefined; passes: Array<PassReference> | undefined; total: bigint | undefined}): FailureDetail {
        return new FailureDetail(
            obj.path,
            obj.role,
            obj.found,
            obj.expected,
            obj.currentRevision,
            obj.changedFields,
            obj.passes,
            obj.total
        );
    }

    public static readonly BaboonDomainVersion = '1.0.0'
    public baboonDomainVersion() {
        return FailureDetail.BaboonDomainVersion
    }
    public static readonly BaboonDomainIdentifier = 'ori.api'
    public baboonDomainIdentifier() {
        return FailureDetail.BaboonDomainIdentifier
    }
    public static readonly BaboonTypeIdentifier = 'ori.api/:#FailureDetail'
    public baboonTypeIdentifier() {
        return FailureDetail.BaboonTypeIdentifier
    }
    public static readonly BaboonSameInVersions = ["1.0.0"]
    public baboonSameInVersions() {
        return FailureDetail.BaboonSameInVersions
    }
    public static readonly BaboonForwardReadable: { readonly [version: string]: string } = { "1.0.0": "identical" }
    public baboonForwardReadable() {
        return FailureDetail.BaboonForwardReadable
    }
    public static readonly BaboonMinReaderVersions: { readonly [tier: string]: string } = { "json-additive": "1.0.0", "prefix-compact": "1.0.0", "prefix-any-mode": "1.0.0", "identical": "1.0.0" }
    public baboonMinReaderVersions() {
        return FailureDetail.BaboonMinReaderVersions
    }
    public static jsonCodec(): FailureDetail_JsonCodec {
        return FailureDetail_JsonCodec.instance
    }
    public static binCodec(): FailureDetail_UEBACodec {
        return FailureDetail_UEBACodec.instance
    }
}

export class FailureDetail_JsonCodec {
    public encode(ctx: BaboonCodecContext, value: FailureDetail): unknown {
        if (this !== FailureDetail_JsonCodec.lazyInstance.value) {
          return FailureDetail_JsonCodec.lazyInstance.value.encode(ctx, value)
        }
    
        return {
            "path": value.path === undefined ? null : value.path,
            "role": value.role === undefined ? null : value.role,
            "found": value.found === undefined ? null : DatabaseHeader_JsonCodec.instance.encode(BaboonCodecContext.Default, value.found),
            "expected": value.expected === undefined ? null : DatabaseHeader_JsonCodec.instance.encode(BaboonCodecContext.Default, value.expected),
            "currentRevision": value.currentRevision === undefined ? null : value.currentRevision.toString(),
            "changedFields": value.changedFields === undefined ? null : Array.from(value.changedFields),
            "passes": value.passes === undefined ? null : Array.from(value.passes).map(item => PassReference_JsonCodec.instance.encode(BaboonCodecContext.Default, item)),
            "total": value.total === undefined ? null : value.total.toString(),
        }
    }
    public decode(ctx: BaboonCodecContext, json: unknown): FailureDetail {
        if (this !== FailureDetail_JsonCodec .lazyInstance.value) {
            return FailureDetail_JsonCodec.lazyInstance.value.decode(ctx, json)
        }
    
        const obj = json as Record<string, unknown>;
        return new FailureDetail (
            obj["path"] === undefined || obj["path"] === null ? undefined : obj["path"] === undefined || obj["path"] === null ? undefined : obj["path"] as string,
            obj["role"] === undefined || obj["role"] === null ? undefined : obj["role"] === undefined || obj["role"] === null ? undefined : obj["role"] as string,
            obj["found"] === undefined || obj["found"] === null ? undefined : obj["found"] === undefined || obj["found"] === null ? undefined : DatabaseHeader_JsonCodec.instance.decode(BaboonCodecContext.Default, obj["found"]),
            obj["expected"] === undefined || obj["expected"] === null ? undefined : obj["expected"] === undefined || obj["expected"] === null ? undefined : DatabaseHeader_JsonCodec.instance.decode(BaboonCodecContext.Default, obj["expected"]),
            obj["currentRevision"] === undefined || obj["currentRevision"] === null ? undefined : obj["currentRevision"] === undefined || obj["currentRevision"] === null ? undefined : BaboonInt64.read(obj["currentRevision"], "i64/u64"),
            obj["changedFields"] === undefined || obj["changedFields"] === null ? undefined : obj["changedFields"] === undefined || obj["changedFields"] === null ? undefined : (obj["changedFields"] as unknown[]).map(item => item as string),
            obj["passes"] === undefined || obj["passes"] === null ? undefined : obj["passes"] === undefined || obj["passes"] === null ? undefined : (obj["passes"] as unknown[]).map(item => PassReference_JsonCodec.instance.decode(BaboonCodecContext.Default, item)),
            obj["total"] === undefined || obj["total"] === null ? undefined : obj["total"] === undefined || obj["total"] === null ? undefined : BaboonInt64.read(obj["total"], "i64/u64"),
        )
    }

    public static readonly BaboonDomainVersion = '1.0.0'
    public baboonDomainVersion() {
        return FailureDetail_JsonCodec.BaboonDomainVersion
    }
    public static readonly BaboonDomainIdentifier = 'ori.api'
    public baboonDomainIdentifier() {
        return FailureDetail_JsonCodec.BaboonDomainIdentifier
    }
    public static readonly BaboonTypeIdentifier = 'ori.api/:#FailureDetail'
    public baboonTypeIdentifier() {
        return FailureDetail_JsonCodec.BaboonTypeIdentifier
    }

    public static lazyInstance = new Lazy(() => new FailureDetail_JsonCodec())
    public static get instance(): FailureDetail_JsonCodec {
        return FailureDetail_JsonCodec.lazyInstance.value
    }
}

export class FailureDetail_UEBACodec {
    public encode(ctx: BaboonCodecContext, value: FailureDetail, writer: BaboonBinWriter): void {
        if (this !== FailureDetail_UEBACodec.lazyInstance.value) {
            FailureDetail_UEBACodec.lazyInstance.value.encode(ctx, value, writer); return;
        }
    
        if (ctx.useIndices) {
            BinTools.writeByte(writer, 0x01);
            const buffer = new BaboonBinWriter();
            {
                const before = buffer.position();
                if (before > 2147483647) throw new BaboonEncoderFailure("UEBA index offset exceeds i32");
            BinTools.writeI32(writer, before);
                if (value.path === undefined) {
                BinTools.writeByte(buffer, 0);
            } else {
                BinTools.writeByte(buffer, 1);
                BinTools.writeString(buffer, value.path);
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
                if (value.role === undefined) {
                BinTools.writeByte(buffer, 0);
            } else {
                BinTools.writeByte(buffer, 1);
                BinTools.writeString(buffer, value.role);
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
                if (value.found === undefined) {
                BinTools.writeByte(buffer, 0);
            } else {
                BinTools.writeByte(buffer, 1);
                DatabaseHeader_UEBACodec.instance.encode(ctx, value.found, buffer);
            }
                const after = buffer.position();
                const length = after - before;
                if (!(length >= 1)) throw new BaboonEncoderFailure("Invalid UEBA field length: " + length);
                if (!([18, 1].includes(length))) throw new BaboonEncoderFailure("Invalid UEBA field length: " + length);
                BinTools.writeI32(writer, length);
            }
            {
                const before = buffer.position();
                if (before > 2147483647) throw new BaboonEncoderFailure("UEBA index offset exceeds i32");
            BinTools.writeI32(writer, before);
                if (value.expected === undefined) {
                BinTools.writeByte(buffer, 0);
            } else {
                BinTools.writeByte(buffer, 1);
                DatabaseHeader_UEBACodec.instance.encode(ctx, value.expected, buffer);
            }
                const after = buffer.position();
                const length = after - before;
                if (!(length >= 1)) throw new BaboonEncoderFailure("Invalid UEBA field length: " + length);
                if (!([18, 1].includes(length))) throw new BaboonEncoderFailure("Invalid UEBA field length: " + length);
                BinTools.writeI32(writer, length);
            }
            {
                const before = buffer.position();
                if (before > 2147483647) throw new BaboonEncoderFailure("UEBA index offset exceeds i32");
            BinTools.writeI32(writer, before);
                if (value.currentRevision === undefined) {
                BinTools.writeByte(buffer, 0);
            } else {
                BinTools.writeByte(buffer, 1);
                BinTools.writeI64(buffer, value.currentRevision);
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
                if (value.changedFields === undefined) {
                BinTools.writeByte(buffer, 0);
            } else {
                BinTools.writeByte(buffer, 1);
                BinTools.writeI32(buffer, Array.from(value.changedFields).length);
                for (const item of value.changedFields) {
                    BinTools.writeString(buffer, item);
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
                if (value.passes === undefined) {
                BinTools.writeByte(buffer, 0);
            } else {
                BinTools.writeByte(buffer, 1);
                BinTools.writeI32(buffer, Array.from(value.passes).length);
                for (const item of value.passes) {
                    PassReference_UEBACodec.instance.encode(ctx, item, buffer);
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
                if (value.total === undefined) {
                BinTools.writeByte(buffer, 0);
            } else {
                BinTools.writeByte(buffer, 1);
                BinTools.writeI64(buffer, value.total);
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
            if (value.path === undefined) {
                BinTools.writeByte(writer, 0);
            } else {
                BinTools.writeByte(writer, 1);
                BinTools.writeString(writer, value.path);
            }
            if (value.role === undefined) {
                BinTools.writeByte(writer, 0);
            } else {
                BinTools.writeByte(writer, 1);
                BinTools.writeString(writer, value.role);
            }
            if (value.found === undefined) {
                BinTools.writeByte(writer, 0);
            } else {
                BinTools.writeByte(writer, 1);
                DatabaseHeader_UEBACodec.instance.encode(ctx, value.found, writer);
            }
            if (value.expected === undefined) {
                BinTools.writeByte(writer, 0);
            } else {
                BinTools.writeByte(writer, 1);
                DatabaseHeader_UEBACodec.instance.encode(ctx, value.expected, writer);
            }
            if (value.currentRevision === undefined) {
                BinTools.writeByte(writer, 0);
            } else {
                BinTools.writeByte(writer, 1);
                BinTools.writeI64(writer, value.currentRevision);
            }
            if (value.changedFields === undefined) {
                BinTools.writeByte(writer, 0);
            } else {
                BinTools.writeByte(writer, 1);
                BinTools.writeI32(writer, Array.from(value.changedFields).length);
                for (const item of value.changedFields) {
                    BinTools.writeString(writer, item);
                }
            }
            if (value.passes === undefined) {
                BinTools.writeByte(writer, 0);
            } else {
                BinTools.writeByte(writer, 1);
                BinTools.writeI32(writer, Array.from(value.passes).length);
                for (const item of value.passes) {
                    PassReference_UEBACodec.instance.encode(ctx, item, writer);
                }
            }
            if (value.total === undefined) {
                BinTools.writeByte(writer, 0);
            } else {
                BinTools.writeByte(writer, 1);
                BinTools.writeI64(writer, value.total);
            }
        }
    }
    
    public decode(ctx: BaboonCodecContext, reader: BaboonBinReader): FailureDetail {
        if (this !== FailureDetail_UEBACodec .lazyInstance.value) {
            return FailureDetail_UEBACodec.lazyInstance.value.decode(ctx, reader)
        }
    
        const indexCount = BinTools.consumeIndex(reader, 8);
        if (ctx.useIndices && indexCount !== 8) throw new BaboonDecoderFailure("Unexpected UEBA index count: " + indexCount);
        const path = (BinTools.readByte(reader) === 0 ? undefined : BinTools.readString(reader));
        const role = (BinTools.readByte(reader) === 0 ? undefined : BinTools.readString(reader));
        const found = (BinTools.readByte(reader) === 0 ? undefined : DatabaseHeader_UEBACodec.instance.decode(ctx, reader));
        const expected = (BinTools.readByte(reader) === 0 ? undefined : DatabaseHeader_UEBACodec.instance.decode(ctx, reader));
        const currentRevision = (BinTools.readByte(reader) === 0 ? undefined : BinTools.readI64(reader));
        const changedFields = (BinTools.readByte(reader) === 0 ? undefined : Array.from({ length: BinTools.readI32(reader) }, () => BinTools.readString(reader)));
        const passes = (BinTools.readByte(reader) === 0 ? undefined : Array.from({ length: BinTools.readI32(reader) }, () => PassReference_UEBACodec.instance.decode(ctx, reader)));
        const total = (BinTools.readByte(reader) === 0 ? undefined : BinTools.readI64(reader));
        return new FailureDetail(
            path,
            role,
            found,
            expected,
            currentRevision,
            changedFields,
            passes,
            total,
        );
    }

    public static readonly BaboonDomainVersion = '1.0.0'
    public baboonDomainVersion() {
        return FailureDetail_UEBACodec.BaboonDomainVersion
    }
    public static readonly BaboonDomainIdentifier = 'ori.api'
    public baboonDomainIdentifier() {
        return FailureDetail_UEBACodec.BaboonDomainIdentifier
    }
    public static readonly BaboonTypeIdentifier = 'ori.api/:#FailureDetail'
    public baboonTypeIdentifier() {
        return FailureDetail_UEBACodec.BaboonTypeIdentifier
    }

    public static lazyInstance = new Lazy(() => new FailureDetail_UEBACodec())
    public static get instance(): FailureDetail_UEBACodec {
        return FailureDetail_UEBACodec.lazyInstance.value
    }
}