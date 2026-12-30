import {type BaboonGeneratedLatest} from '../../BaboonSharedRuntime'
import {BaboonBinReader, BaboonBinWriter, BaboonCodecContext, BaboonDecoderFailure, BaboonEncoderFailure, BaboonInt64, BinTools, Lazy} from '../../BaboonSharedRuntime'

export class ContextFinding implements BaboonGeneratedLatest {
    private readonly _id: string;
    private readonly _revision: bigint;
    private readonly _title: string;
    private readonly _titleTruncated: boolean;
    private readonly _affected: string;
    private readonly _findingKind: string;
    private readonly _status: string;
    private readonly _findingStatus: string | undefined;
    private readonly _severity: string | undefined;
    private readonly _blocking: boolean | undefined;

    constructor(id: string, revision: bigint, title: string, titleTruncated: boolean, affected: string, findingKind: string, status: string, findingStatus: string | undefined, severity: string | undefined, blocking: boolean | undefined) {
        this._id = id
        this._revision = revision
        this._title = title
        this._titleTruncated = titleTruncated
        this._affected = affected
        this._findingKind = findingKind
        this._status = status
        this._findingStatus = findingStatus
        this._severity = severity
        this._blocking = blocking
    }

    public get id(): string {
        return this._id;
    }
    public get revision(): bigint {
        return this._revision;
    }
    public get title(): string {
        return this._title;
    }
    public get titleTruncated(): boolean {
        return this._titleTruncated;
    }
    public get affected(): string {
        return this._affected;
    }
    public get findingKind(): string {
        return this._findingKind;
    }
    public get status(): string {
        return this._status;
    }
    public get findingStatus(): string | undefined {
        return this._findingStatus;
    }
    public get severity(): string | undefined {
        return this._severity;
    }
    public get blocking(): boolean | undefined {
        return this._blocking;
    }

    public toJSON(): Record<string, unknown> {
        return {
            id: this._id,
            revision: this._revision,
            title: this._title,
            titleTruncated: this._titleTruncated,
            affected: this._affected,
            findingKind: this._findingKind,
            status: this._status,
            findingStatus: this._findingStatus !== undefined ? this._findingStatus : undefined,
            severity: this._severity !== undefined ? this._severity : undefined,
            blocking: this._blocking !== undefined ? this._blocking : undefined
        };
    }

    public with(overrides: {id?: string; revision?: bigint; title?: string; titleTruncated?: boolean; affected?: string; findingKind?: string; status?: string; findingStatus?: string | undefined; severity?: string | undefined; blocking?: boolean | undefined}): ContextFinding {
        return new ContextFinding(
            'id' in overrides ? overrides.id! : this._id,
            'revision' in overrides ? overrides.revision! : this._revision,
            'title' in overrides ? overrides.title! : this._title,
            'titleTruncated' in overrides ? overrides.titleTruncated! : this._titleTruncated,
            'affected' in overrides ? overrides.affected! : this._affected,
            'findingKind' in overrides ? overrides.findingKind! : this._findingKind,
            'status' in overrides ? overrides.status! : this._status,
            'findingStatus' in overrides ? overrides.findingStatus! : this._findingStatus,
            'severity' in overrides ? overrides.severity! : this._severity,
            'blocking' in overrides ? overrides.blocking! : this._blocking
        );
    }

    public static fromPlain(obj: {id: string; revision: bigint; title: string; titleTruncated: boolean; affected: string; findingKind: string; status: string; findingStatus: string | undefined; severity: string | undefined; blocking: boolean | undefined}): ContextFinding {
        return new ContextFinding(
            obj.id,
            obj.revision,
            obj.title,
            obj.titleTruncated,
            obj.affected,
            obj.findingKind,
            obj.status,
            obj.findingStatus,
            obj.severity,
            obj.blocking
        );
    }

    public static readonly BaboonDomainVersion = '1.0.0'
    public baboonDomainVersion() {
        return ContextFinding.BaboonDomainVersion
    }
    public static readonly BaboonDomainIdentifier = 'ori.api'
    public baboonDomainIdentifier() {
        return ContextFinding.BaboonDomainIdentifier
    }
    public static readonly BaboonTypeIdentifier = 'ori.api/:#ContextFinding'
    public baboonTypeIdentifier() {
        return ContextFinding.BaboonTypeIdentifier
    }
    public static readonly BaboonSameInVersions = ["1.0.0"]
    public baboonSameInVersions() {
        return ContextFinding.BaboonSameInVersions
    }
    public static readonly BaboonForwardReadable: { readonly [version: string]: string } = { "1.0.0": "identical" }
    public baboonForwardReadable() {
        return ContextFinding.BaboonForwardReadable
    }
    public static readonly BaboonMinReaderVersions: { readonly [tier: string]: string } = { "json-additive": "1.0.0", "prefix-compact": "1.0.0", "prefix-any-mode": "1.0.0", "identical": "1.0.0" }
    public baboonMinReaderVersions() {
        return ContextFinding.BaboonMinReaderVersions
    }
    public static jsonCodec(): ContextFinding_JsonCodec {
        return ContextFinding_JsonCodec.instance
    }
    public static binCodec(): ContextFinding_UEBACodec {
        return ContextFinding_UEBACodec.instance
    }
}

export class ContextFinding_JsonCodec {
    public encode(ctx: BaboonCodecContext, value: ContextFinding): unknown {
        if (this !== ContextFinding_JsonCodec.lazyInstance.value) {
          return ContextFinding_JsonCodec.lazyInstance.value.encode(ctx, value)
        }
    
        return {
            "id": value.id,
            "revision": value.revision.toString(),
            "title": value.title,
            "titleTruncated": value.titleTruncated,
            "affected": value.affected,
            "findingKind": value.findingKind,
            "status": value.status,
            "findingStatus": value.findingStatus === undefined ? null : value.findingStatus,
            "severity": value.severity === undefined ? null : value.severity,
            "blocking": value.blocking === undefined ? null : value.blocking,
        }
    }
    public decode(ctx: BaboonCodecContext, json: unknown): ContextFinding {
        if (this !== ContextFinding_JsonCodec .lazyInstance.value) {
            return ContextFinding_JsonCodec.lazyInstance.value.decode(ctx, json)
        }
    
        const obj = json as Record<string, unknown>;
        return new ContextFinding (
            obj["id"] as string,
            BaboonInt64.read(obj["revision"], "i64/u64"),
            obj["title"] as string,
            obj["titleTruncated"] as boolean,
            obj["affected"] as string,
            obj["findingKind"] as string,
            obj["status"] as string,
            obj["findingStatus"] === undefined || obj["findingStatus"] === null ? undefined : obj["findingStatus"] === undefined || obj["findingStatus"] === null ? undefined : obj["findingStatus"] as string,
            obj["severity"] === undefined || obj["severity"] === null ? undefined : obj["severity"] === undefined || obj["severity"] === null ? undefined : obj["severity"] as string,
            obj["blocking"] === undefined || obj["blocking"] === null ? undefined : obj["blocking"] === undefined || obj["blocking"] === null ? undefined : obj["blocking"] as boolean,
        )
    }

    public static readonly BaboonDomainVersion = '1.0.0'
    public baboonDomainVersion() {
        return ContextFinding_JsonCodec.BaboonDomainVersion
    }
    public static readonly BaboonDomainIdentifier = 'ori.api'
    public baboonDomainIdentifier() {
        return ContextFinding_JsonCodec.BaboonDomainIdentifier
    }
    public static readonly BaboonTypeIdentifier = 'ori.api/:#ContextFinding'
    public baboonTypeIdentifier() {
        return ContextFinding_JsonCodec.BaboonTypeIdentifier
    }

    public static lazyInstance = new Lazy(() => new ContextFinding_JsonCodec())
    public static get instance(): ContextFinding_JsonCodec {
        return ContextFinding_JsonCodec.lazyInstance.value
    }
}

export class ContextFinding_UEBACodec {
    public encode(ctx: BaboonCodecContext, value: ContextFinding, writer: BaboonBinWriter): void {
        if (this !== ContextFinding_UEBACodec.lazyInstance.value) {
            ContextFinding_UEBACodec.lazyInstance.value.encode(ctx, value, writer); return;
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
                
                BinTools.writeI64(buffer, value.revision);
                const after = buffer.position();
                const length = after - before;
                if (!(length === 8)) throw new BaboonEncoderFailure("Invalid UEBA field length: " + length);
                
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
            {
                const before = buffer.position();
                
                BinTools.writeBool(buffer, value.titleTruncated);
                const after = buffer.position();
                const length = after - before;
                if (!(length === 1)) throw new BaboonEncoderFailure("Invalid UEBA field length: " + length);
                
            }
            {
                const before = buffer.position();
                if (before > 2147483647) throw new BaboonEncoderFailure("UEBA index offset exceeds i32");
            BinTools.writeI32(writer, before);
                BinTools.writeString(buffer, value.affected);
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
                BinTools.writeString(buffer, value.findingKind);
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
                BinTools.writeString(buffer, value.status);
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
                if (value.findingStatus === undefined) {
                BinTools.writeByte(buffer, 0);
            } else {
                BinTools.writeByte(buffer, 1);
                BinTools.writeString(buffer, value.findingStatus);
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
                if (value.severity === undefined) {
                BinTools.writeByte(buffer, 0);
            } else {
                BinTools.writeByte(buffer, 1);
                BinTools.writeString(buffer, value.severity);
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
                if (value.blocking === undefined) {
                BinTools.writeByte(buffer, 0);
            } else {
                BinTools.writeByte(buffer, 1);
                BinTools.writeBool(buffer, value.blocking);
            }
                const after = buffer.position();
                const length = after - before;
                if (!(length >= 1)) throw new BaboonEncoderFailure("Invalid UEBA field length: " + length);
                if (!([2, 1].includes(length))) throw new BaboonEncoderFailure("Invalid UEBA field length: " + length);
                BinTools.writeI32(writer, length);
            }
            writer.writeAll(buffer.toBytes());
        } else {
            BinTools.writeByte(writer, 0x00)
            BinTools.writeString(writer, value.id);
            BinTools.writeI64(writer, value.revision);
            BinTools.writeString(writer, value.title);
            BinTools.writeBool(writer, value.titleTruncated);
            BinTools.writeString(writer, value.affected);
            BinTools.writeString(writer, value.findingKind);
            BinTools.writeString(writer, value.status);
            if (value.findingStatus === undefined) {
                BinTools.writeByte(writer, 0);
            } else {
                BinTools.writeByte(writer, 1);
                BinTools.writeString(writer, value.findingStatus);
            }
            if (value.severity === undefined) {
                BinTools.writeByte(writer, 0);
            } else {
                BinTools.writeByte(writer, 1);
                BinTools.writeString(writer, value.severity);
            }
            if (value.blocking === undefined) {
                BinTools.writeByte(writer, 0);
            } else {
                BinTools.writeByte(writer, 1);
                BinTools.writeBool(writer, value.blocking);
            }
        }
    }
    
    public decode(ctx: BaboonCodecContext, reader: BaboonBinReader): ContextFinding {
        if (this !== ContextFinding_UEBACodec .lazyInstance.value) {
            return ContextFinding_UEBACodec.lazyInstance.value.decode(ctx, reader)
        }
    
        const indexCount = BinTools.consumeIndex(reader, 8);
        if (ctx.useIndices && indexCount !== 8) throw new BaboonDecoderFailure("Unexpected UEBA index count: " + indexCount);
        const id = BinTools.readString(reader);
        const revision = BinTools.readI64(reader);
        const title = BinTools.readString(reader);
        const titleTruncated = BinTools.readBool(reader);
        const affected = BinTools.readString(reader);
        const findingKind = BinTools.readString(reader);
        const status = BinTools.readString(reader);
        const findingStatus = (BinTools.readByte(reader) === 0 ? undefined : BinTools.readString(reader));
        const severity = (BinTools.readByte(reader) === 0 ? undefined : BinTools.readString(reader));
        const blocking = (BinTools.readByte(reader) === 0 ? undefined : BinTools.readBool(reader));
        return new ContextFinding(
            id,
            revision,
            title,
            titleTruncated,
            affected,
            findingKind,
            status,
            findingStatus,
            severity,
            blocking,
        );
    }

    public static readonly BaboonDomainVersion = '1.0.0'
    public baboonDomainVersion() {
        return ContextFinding_UEBACodec.BaboonDomainVersion
    }
    public static readonly BaboonDomainIdentifier = 'ori.api'
    public baboonDomainIdentifier() {
        return ContextFinding_UEBACodec.BaboonDomainIdentifier
    }
    public static readonly BaboonTypeIdentifier = 'ori.api/:#ContextFinding'
    public baboonTypeIdentifier() {
        return ContextFinding_UEBACodec.BaboonTypeIdentifier
    }

    public static lazyInstance = new Lazy(() => new ContextFinding_UEBACodec())
    public static get instance(): ContextFinding_UEBACodec {
        return ContextFinding_UEBACodec.lazyInstance.value
    }
}