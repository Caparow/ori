import {type BaboonGeneratedLatest} from '../../../../BaboonSharedRuntime'
import {BaboonBinReader, BaboonBinWriter, BaboonCodecContext, BaboonDecoderFailure, BaboonEncoderFailure, BaboonInt64, BinTools, Lazy} from '../../../../BaboonSharedRuntime'

export class Out implements BaboonGeneratedLatest {
    private readonly _project: string;
    private readonly _sourceId: bigint;
    private readonly _sourceFamily: string;
    private readonly _sourceKind: string;
    private readonly _taskId: string | undefined;
    private readonly _label: string;
    private readonly _location: string;
    private readonly _revision: string;
    private readonly _digest: string;
    private readonly _offset: bigint;
    private readonly _nextOffset: bigint | undefined;
    private readonly _totalBytes: bigint;
    private readonly _text: string;

    constructor(project: string, sourceId: bigint, sourceFamily: string, sourceKind: string, taskId: string | undefined, label: string, location: string, revision: string, digest: string, offset: bigint, nextOffset: bigint | undefined, totalBytes: bigint, text: string) {
        this._project = project
        this._sourceId = sourceId
        this._sourceFamily = sourceFamily
        this._sourceKind = sourceKind
        this._taskId = taskId
        this._label = label
        this._location = location
        this._revision = revision
        this._digest = digest
        this._offset = offset
        this._nextOffset = nextOffset
        this._totalBytes = totalBytes
        this._text = text
    }

    public get project(): string {
        return this._project;
    }
    public get sourceId(): bigint {
        return this._sourceId;
    }
    public get sourceFamily(): string {
        return this._sourceFamily;
    }
    public get sourceKind(): string {
        return this._sourceKind;
    }
    public get taskId(): string | undefined {
        return this._taskId;
    }
    public get label(): string {
        return this._label;
    }
    public get location(): string {
        return this._location;
    }
    public get revision(): string {
        return this._revision;
    }
    public get digest(): string {
        return this._digest;
    }
    public get offset(): bigint {
        return this._offset;
    }
    public get nextOffset(): bigint | undefined {
        return this._nextOffset;
    }
    public get totalBytes(): bigint {
        return this._totalBytes;
    }
    public get text(): string {
        return this._text;
    }

    public toJSON(): Record<string, unknown> {
        return {
            project: this._project,
            sourceId: this._sourceId,
            sourceFamily: this._sourceFamily,
            sourceKind: this._sourceKind,
            taskId: this._taskId !== undefined ? this._taskId : undefined,
            label: this._label,
            location: this._location,
            revision: this._revision,
            digest: this._digest,
            offset: this._offset,
            nextOffset: this._nextOffset !== undefined ? this._nextOffset : undefined,
            totalBytes: this._totalBytes,
            text: this._text
        };
    }

    public with(overrides: {project?: string; sourceId?: bigint; sourceFamily?: string; sourceKind?: string; taskId?: string | undefined; label?: string; location?: string; revision?: string; digest?: string; offset?: bigint; nextOffset?: bigint | undefined; totalBytes?: bigint; text?: string}): Out {
        return new Out(
            'project' in overrides ? overrides.project! : this._project,
            'sourceId' in overrides ? overrides.sourceId! : this._sourceId,
            'sourceFamily' in overrides ? overrides.sourceFamily! : this._sourceFamily,
            'sourceKind' in overrides ? overrides.sourceKind! : this._sourceKind,
            'taskId' in overrides ? overrides.taskId! : this._taskId,
            'label' in overrides ? overrides.label! : this._label,
            'location' in overrides ? overrides.location! : this._location,
            'revision' in overrides ? overrides.revision! : this._revision,
            'digest' in overrides ? overrides.digest! : this._digest,
            'offset' in overrides ? overrides.offset! : this._offset,
            'nextOffset' in overrides ? overrides.nextOffset! : this._nextOffset,
            'totalBytes' in overrides ? overrides.totalBytes! : this._totalBytes,
            'text' in overrides ? overrides.text! : this._text
        );
    }

    public static fromPlain(obj: {project: string; sourceId: bigint; sourceFamily: string; sourceKind: string; taskId: string | undefined; label: string; location: string; revision: string; digest: string; offset: bigint; nextOffset: bigint | undefined; totalBytes: bigint; text: string}): Out {
        return new Out(
            obj.project,
            obj.sourceId,
            obj.sourceFamily,
            obj.sourceKind,
            obj.taskId,
            obj.label,
            obj.location,
            obj.revision,
            obj.digest,
            obj.offset,
            obj.nextOffset,
            obj.totalBytes,
            obj.text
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
    public static readonly BaboonTypeIdentifier = 'ori.api/SearchService/searchRead#out'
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
            "project": value.project,
            "sourceId": value.sourceId.toString(),
            "sourceFamily": value.sourceFamily,
            "sourceKind": value.sourceKind,
            "taskId": value.taskId === undefined ? null : value.taskId,
            "label": value.label,
            "location": value.location,
            "revision": value.revision,
            "digest": value.digest,
            "offset": value.offset.toString(),
            "nextOffset": value.nextOffset === undefined ? null : value.nextOffset.toString(),
            "totalBytes": value.totalBytes.toString(),
            "text": value.text,
        }
    }
    public decode(ctx: BaboonCodecContext, json: unknown): Out {
        if (this !== Out_JsonCodec .lazyInstance.value) {
            return Out_JsonCodec.lazyInstance.value.decode(ctx, json)
        }
    
        const obj = json as Record<string, unknown>;
        return new Out (
            obj["project"] as string,
            BaboonInt64.read(obj["sourceId"], "i64/u64"),
            obj["sourceFamily"] as string,
            obj["sourceKind"] as string,
            obj["taskId"] === undefined || obj["taskId"] === null ? undefined : obj["taskId"] === undefined || obj["taskId"] === null ? undefined : obj["taskId"] as string,
            obj["label"] as string,
            obj["location"] as string,
            obj["revision"] as string,
            obj["digest"] as string,
            BaboonInt64.read(obj["offset"], "i64/u64"),
            obj["nextOffset"] === undefined || obj["nextOffset"] === null ? undefined : obj["nextOffset"] === undefined || obj["nextOffset"] === null ? undefined : BaboonInt64.read(obj["nextOffset"], "i64/u64"),
            BaboonInt64.read(obj["totalBytes"], "i64/u64"),
            obj["text"] as string,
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
    public static readonly BaboonTypeIdentifier = 'ori.api/SearchService/searchRead#out'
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
                BinTools.writeString(buffer, value.project);
                const after = buffer.position();
                const length = after - before;
                if (!(length >= 1)) throw new BaboonEncoderFailure("Invalid UEBA field length: " + length);
                if (!(length <= 2147483647)) throw new BaboonEncoderFailure("Invalid UEBA field length: " + length);
                BinTools.writeI32(writer, length);
            }
            {
                const before = buffer.position();
                
                BinTools.writeI64(buffer, value.sourceId);
                const after = buffer.position();
                const length = after - before;
                if (!(length === 8)) throw new BaboonEncoderFailure("Invalid UEBA field length: " + length);
                
            }
            {
                const before = buffer.position();
                if (before > 2147483647) throw new BaboonEncoderFailure("UEBA index offset exceeds i32");
            BinTools.writeI32(writer, before);
                BinTools.writeString(buffer, value.sourceFamily);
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
                BinTools.writeString(buffer, value.sourceKind);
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
                if (value.taskId === undefined) {
                BinTools.writeByte(buffer, 0);
            } else {
                BinTools.writeByte(buffer, 1);
                BinTools.writeString(buffer, value.taskId);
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
                BinTools.writeString(buffer, value.label);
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
                BinTools.writeString(buffer, value.location);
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
                BinTools.writeString(buffer, value.revision);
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
                BinTools.writeString(buffer, value.digest);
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
                if (before > 2147483647) throw new BaboonEncoderFailure("UEBA index offset exceeds i32");
            BinTools.writeI32(writer, before);
                if (value.nextOffset === undefined) {
                BinTools.writeByte(buffer, 0);
            } else {
                BinTools.writeByte(buffer, 1);
                BinTools.writeI64(buffer, value.nextOffset);
            }
                const after = buffer.position();
                const length = after - before;
                if (!(length >= 1)) throw new BaboonEncoderFailure("Invalid UEBA field length: " + length);
                if (!([9, 1].includes(length))) throw new BaboonEncoderFailure("Invalid UEBA field length: " + length);
                BinTools.writeI32(writer, length);
            }
            {
                const before = buffer.position();
                
                BinTools.writeI64(buffer, value.totalBytes);
                const after = buffer.position();
                const length = after - before;
                if (!(length === 8)) throw new BaboonEncoderFailure("Invalid UEBA field length: " + length);
                
            }
            {
                const before = buffer.position();
                if (before > 2147483647) throw new BaboonEncoderFailure("UEBA index offset exceeds i32");
            BinTools.writeI32(writer, before);
                BinTools.writeString(buffer, value.text);
                const after = buffer.position();
                const length = after - before;
                if (!(length >= 1)) throw new BaboonEncoderFailure("Invalid UEBA field length: " + length);
                if (!(length <= 2147483647)) throw new BaboonEncoderFailure("Invalid UEBA field length: " + length);
                BinTools.writeI32(writer, length);
            }
            writer.writeAll(buffer.toBytes());
        } else {
            BinTools.writeByte(writer, 0x00)
            BinTools.writeString(writer, value.project);
            BinTools.writeI64(writer, value.sourceId);
            BinTools.writeString(writer, value.sourceFamily);
            BinTools.writeString(writer, value.sourceKind);
            if (value.taskId === undefined) {
                BinTools.writeByte(writer, 0);
            } else {
                BinTools.writeByte(writer, 1);
                BinTools.writeString(writer, value.taskId);
            }
            BinTools.writeString(writer, value.label);
            BinTools.writeString(writer, value.location);
            BinTools.writeString(writer, value.revision);
            BinTools.writeString(writer, value.digest);
            BinTools.writeI64(writer, value.offset);
            if (value.nextOffset === undefined) {
                BinTools.writeByte(writer, 0);
            } else {
                BinTools.writeByte(writer, 1);
                BinTools.writeI64(writer, value.nextOffset);
            }
            BinTools.writeI64(writer, value.totalBytes);
            BinTools.writeString(writer, value.text);
        }
    }
    
    public decode(ctx: BaboonCodecContext, reader: BaboonBinReader): Out {
        if (this !== Out_UEBACodec .lazyInstance.value) {
            return Out_UEBACodec.lazyInstance.value.decode(ctx, reader)
        }
    
        const indexCount = BinTools.consumeIndex(reader, 10);
        if (ctx.useIndices && indexCount !== 10) throw new BaboonDecoderFailure("Unexpected UEBA index count: " + indexCount);
        const project = BinTools.readString(reader);
        const sourceId = BinTools.readI64(reader);
        const sourceFamily = BinTools.readString(reader);
        const sourceKind = BinTools.readString(reader);
        const taskId = (BinTools.readByte(reader) === 0 ? undefined : BinTools.readString(reader));
        const label = BinTools.readString(reader);
        const location = BinTools.readString(reader);
        const revision = BinTools.readString(reader);
        const digest = BinTools.readString(reader);
        const offset = BinTools.readI64(reader);
        const nextOffset = (BinTools.readByte(reader) === 0 ? undefined : BinTools.readI64(reader));
        const totalBytes = BinTools.readI64(reader);
        const text = BinTools.readString(reader);
        return new Out(
            project,
            sourceId,
            sourceFamily,
            sourceKind,
            taskId,
            label,
            location,
            revision,
            digest,
            offset,
            nextOffset,
            totalBytes,
            text,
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
    public static readonly BaboonTypeIdentifier = 'ori.api/SearchService/searchRead#out'
    public baboonTypeIdentifier() {
        return Out_UEBACodec.BaboonTypeIdentifier
    }

    public static lazyInstance = new Lazy(() => new Out_UEBACodec())
    public static get instance(): Out_UEBACodec {
        return Out_UEBACodec.lazyInstance.value
    }
}