import {type BaboonGeneratedLatest} from '../../../../BaboonSharedRuntime'
import {BaboonBinReader, BaboonBinWriter, BaboonCodecContext, BaboonDecoderFailure, BaboonEncoderFailure, BaboonInt64, BinTools, Lazy} from '../../../../BaboonSharedRuntime'

export class Out implements BaboonGeneratedLatest {
    private readonly _project: string | undefined;
    private readonly _taskId: string | undefined;
    private readonly _text: string;
    private readonly _eof: boolean;
    private readonly _nextCursor: string | undefined;
    private readonly _offset: bigint | undefined;
    private readonly _total: bigint | undefined;

    constructor(project: string | undefined, taskId: string | undefined, text: string, eof: boolean, nextCursor: string | undefined, offset: bigint | undefined, total: bigint | undefined) {
        this._project = project
        this._taskId = taskId
        this._text = text
        this._eof = eof
        this._nextCursor = nextCursor
        this._offset = offset
        this._total = total
    }

    public get project(): string | undefined {
        return this._project;
    }
    public get taskId(): string | undefined {
        return this._taskId;
    }
    public get text(): string {
        return this._text;
    }
    public get eof(): boolean {
        return this._eof;
    }
    public get nextCursor(): string | undefined {
        return this._nextCursor;
    }
    public get offset(): bigint | undefined {
        return this._offset;
    }
    public get total(): bigint | undefined {
        return this._total;
    }

    public toJSON(): Record<string, unknown> {
        return {
            project: this._project !== undefined ? this._project : undefined,
            taskId: this._taskId !== undefined ? this._taskId : undefined,
            text: this._text,
            eof: this._eof,
            nextCursor: this._nextCursor !== undefined ? this._nextCursor : undefined,
            offset: this._offset !== undefined ? this._offset : undefined,
            total: this._total !== undefined ? this._total : undefined
        };
    }

    public with(overrides: {project?: string | undefined; taskId?: string | undefined; text?: string; eof?: boolean; nextCursor?: string | undefined; offset?: bigint | undefined; total?: bigint | undefined}): Out {
        return new Out(
            'project' in overrides ? overrides.project! : this._project,
            'taskId' in overrides ? overrides.taskId! : this._taskId,
            'text' in overrides ? overrides.text! : this._text,
            'eof' in overrides ? overrides.eof! : this._eof,
            'nextCursor' in overrides ? overrides.nextCursor! : this._nextCursor,
            'offset' in overrides ? overrides.offset! : this._offset,
            'total' in overrides ? overrides.total! : this._total
        );
    }

    public static fromPlain(obj: {project: string | undefined; taskId: string | undefined; text: string; eof: boolean; nextCursor: string | undefined; offset: bigint | undefined; total: bigint | undefined}): Out {
        return new Out(
            obj.project,
            obj.taskId,
            obj.text,
            obj.eof,
            obj.nextCursor,
            obj.offset,
            obj.total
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
    public static readonly BaboonTypeIdentifier = 'ori.api/TaskService/taskRead#out'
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
            "project": value.project === undefined ? null : value.project,
            "taskId": value.taskId === undefined ? null : value.taskId,
            "text": value.text,
            "eof": value.eof,
            "nextCursor": value.nextCursor === undefined ? null : value.nextCursor,
            "offset": value.offset === undefined ? null : value.offset.toString(),
            "total": value.total === undefined ? null : value.total.toString(),
        }
    }
    public decode(ctx: BaboonCodecContext, json: unknown): Out {
        if (this !== Out_JsonCodec .lazyInstance.value) {
            return Out_JsonCodec.lazyInstance.value.decode(ctx, json)
        }
    
        const obj = json as Record<string, unknown>;
        return new Out (
            obj["project"] === undefined || obj["project"] === null ? undefined : obj["project"] === undefined || obj["project"] === null ? undefined : obj["project"] as string,
            obj["taskId"] === undefined || obj["taskId"] === null ? undefined : obj["taskId"] === undefined || obj["taskId"] === null ? undefined : obj["taskId"] as string,
            obj["text"] as string,
            obj["eof"] as boolean,
            obj["nextCursor"] === undefined || obj["nextCursor"] === null ? undefined : obj["nextCursor"] === undefined || obj["nextCursor"] === null ? undefined : obj["nextCursor"] as string,
            obj["offset"] === undefined || obj["offset"] === null ? undefined : obj["offset"] === undefined || obj["offset"] === null ? undefined : BaboonInt64.read(obj["offset"], "i64/u64"),
            obj["total"] === undefined || obj["total"] === null ? undefined : obj["total"] === undefined || obj["total"] === null ? undefined : BaboonInt64.read(obj["total"], "i64/u64"),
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
    public static readonly BaboonTypeIdentifier = 'ori.api/TaskService/taskRead#out'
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
                if (value.project === undefined) {
                BinTools.writeByte(buffer, 0);
            } else {
                BinTools.writeByte(buffer, 1);
                BinTools.writeString(buffer, value.project);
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
                BinTools.writeString(buffer, value.text);
                const after = buffer.position();
                const length = after - before;
                if (!(length >= 1)) throw new BaboonEncoderFailure("Invalid UEBA field length: " + length);
                if (!(length <= 2147483647)) throw new BaboonEncoderFailure("Invalid UEBA field length: " + length);
                BinTools.writeI32(writer, length);
            }
            {
                const before = buffer.position();
                
                BinTools.writeBool(buffer, value.eof);
                const after = buffer.position();
                const length = after - before;
                if (!(length === 1)) throw new BaboonEncoderFailure("Invalid UEBA field length: " + length);
                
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
            {
                const before = buffer.position();
                if (before > 2147483647) throw new BaboonEncoderFailure("UEBA index offset exceeds i32");
            BinTools.writeI32(writer, before);
                if (value.offset === undefined) {
                BinTools.writeByte(buffer, 0);
            } else {
                BinTools.writeByte(buffer, 1);
                BinTools.writeI64(buffer, value.offset);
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
            if (value.project === undefined) {
                BinTools.writeByte(writer, 0);
            } else {
                BinTools.writeByte(writer, 1);
                BinTools.writeString(writer, value.project);
            }
            if (value.taskId === undefined) {
                BinTools.writeByte(writer, 0);
            } else {
                BinTools.writeByte(writer, 1);
                BinTools.writeString(writer, value.taskId);
            }
            BinTools.writeString(writer, value.text);
            BinTools.writeBool(writer, value.eof);
            if (value.nextCursor === undefined) {
                BinTools.writeByte(writer, 0);
            } else {
                BinTools.writeByte(writer, 1);
                BinTools.writeString(writer, value.nextCursor);
            }
            if (value.offset === undefined) {
                BinTools.writeByte(writer, 0);
            } else {
                BinTools.writeByte(writer, 1);
                BinTools.writeI64(writer, value.offset);
            }
            if (value.total === undefined) {
                BinTools.writeByte(writer, 0);
            } else {
                BinTools.writeByte(writer, 1);
                BinTools.writeI64(writer, value.total);
            }
        }
    }
    
    public decode(ctx: BaboonCodecContext, reader: BaboonBinReader): Out {
        if (this !== Out_UEBACodec .lazyInstance.value) {
            return Out_UEBACodec.lazyInstance.value.decode(ctx, reader)
        }
    
        const indexCount = BinTools.consumeIndex(reader, 6);
        if (ctx.useIndices && indexCount !== 6) throw new BaboonDecoderFailure("Unexpected UEBA index count: " + indexCount);
        const project = (BinTools.readByte(reader) === 0 ? undefined : BinTools.readString(reader));
        const taskId = (BinTools.readByte(reader) === 0 ? undefined : BinTools.readString(reader));
        const text = BinTools.readString(reader);
        const eof = BinTools.readBool(reader);
        const nextCursor = (BinTools.readByte(reader) === 0 ? undefined : BinTools.readString(reader));
        const offset = (BinTools.readByte(reader) === 0 ? undefined : BinTools.readI64(reader));
        const total = (BinTools.readByte(reader) === 0 ? undefined : BinTools.readI64(reader));
        return new Out(
            project,
            taskId,
            text,
            eof,
            nextCursor,
            offset,
            total,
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
    public static readonly BaboonTypeIdentifier = 'ori.api/TaskService/taskRead#out'
    public baboonTypeIdentifier() {
        return Out_UEBACodec.BaboonTypeIdentifier
    }

    public static lazyInstance = new Lazy(() => new Out_UEBACodec())
    public static get instance(): Out_UEBACodec {
        return Out_UEBACodec.lazyInstance.value
    }
}