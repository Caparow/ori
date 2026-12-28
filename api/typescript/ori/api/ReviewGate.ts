import {type BaboonGeneratedLatest} from '../../BaboonSharedRuntime'
import {BaboonBinReader, BaboonBinWriter, BaboonCodecContext, BaboonDecoderFailure, BaboonEncoderFailure, BaboonInt64, BinTools, Lazy} from '../../BaboonSharedRuntime'

export class ReviewGate implements BaboonGeneratedLatest {
    private readonly _taskId: string;
    private readonly _project: string | undefined;
    private readonly _title: string;
    private readonly _lens: string | undefined;
    private readonly _verdict: string | undefined;
    private readonly _revisionReviewed: string | undefined;
    private readonly _openBlockingFindings: bigint;

    constructor(taskId: string, project: string | undefined, title: string, lens: string | undefined, verdict: string | undefined, revisionReviewed: string | undefined, openBlockingFindings: bigint) {
        this._taskId = taskId
        this._project = project
        this._title = title
        this._lens = lens
        this._verdict = verdict
        this._revisionReviewed = revisionReviewed
        this._openBlockingFindings = openBlockingFindings
    }

    public get taskId(): string {
        return this._taskId;
    }
    public get project(): string | undefined {
        return this._project;
    }
    public get title(): string {
        return this._title;
    }
    public get lens(): string | undefined {
        return this._lens;
    }
    public get verdict(): string | undefined {
        return this._verdict;
    }
    public get revisionReviewed(): string | undefined {
        return this._revisionReviewed;
    }
    public get openBlockingFindings(): bigint {
        return this._openBlockingFindings;
    }

    public toJSON(): Record<string, unknown> {
        return {
            taskId: this._taskId,
            project: this._project !== undefined ? this._project : undefined,
            title: this._title,
            lens: this._lens !== undefined ? this._lens : undefined,
            verdict: this._verdict !== undefined ? this._verdict : undefined,
            revisionReviewed: this._revisionReviewed !== undefined ? this._revisionReviewed : undefined,
            openBlockingFindings: this._openBlockingFindings
        };
    }

    public with(overrides: {taskId?: string; project?: string | undefined; title?: string; lens?: string | undefined; verdict?: string | undefined; revisionReviewed?: string | undefined; openBlockingFindings?: bigint}): ReviewGate {
        return new ReviewGate(
            'taskId' in overrides ? overrides.taskId! : this._taskId,
            'project' in overrides ? overrides.project! : this._project,
            'title' in overrides ? overrides.title! : this._title,
            'lens' in overrides ? overrides.lens! : this._lens,
            'verdict' in overrides ? overrides.verdict! : this._verdict,
            'revisionReviewed' in overrides ? overrides.revisionReviewed! : this._revisionReviewed,
            'openBlockingFindings' in overrides ? overrides.openBlockingFindings! : this._openBlockingFindings
        );
    }

    public static fromPlain(obj: {taskId: string; project: string | undefined; title: string; lens: string | undefined; verdict: string | undefined; revisionReviewed: string | undefined; openBlockingFindings: bigint}): ReviewGate {
        return new ReviewGate(
            obj.taskId,
            obj.project,
            obj.title,
            obj.lens,
            obj.verdict,
            obj.revisionReviewed,
            obj.openBlockingFindings
        );
    }

    public static readonly BaboonDomainVersion = '1.0.0'
    public baboonDomainVersion() {
        return ReviewGate.BaboonDomainVersion
    }
    public static readonly BaboonDomainIdentifier = 'ori.api'
    public baboonDomainIdentifier() {
        return ReviewGate.BaboonDomainIdentifier
    }
    public static readonly BaboonTypeIdentifier = 'ori.api/:#ReviewGate'
    public baboonTypeIdentifier() {
        return ReviewGate.BaboonTypeIdentifier
    }
    public static readonly BaboonSameInVersions = ["1.0.0"]
    public baboonSameInVersions() {
        return ReviewGate.BaboonSameInVersions
    }
    public static readonly BaboonForwardReadable: { readonly [version: string]: string } = { "1.0.0": "identical" }
    public baboonForwardReadable() {
        return ReviewGate.BaboonForwardReadable
    }
    public static readonly BaboonMinReaderVersions: { readonly [tier: string]: string } = { "json-additive": "1.0.0", "prefix-compact": "1.0.0", "prefix-any-mode": "1.0.0", "identical": "1.0.0" }
    public baboonMinReaderVersions() {
        return ReviewGate.BaboonMinReaderVersions
    }
    public static jsonCodec(): ReviewGate_JsonCodec {
        return ReviewGate_JsonCodec.instance
    }
    public static binCodec(): ReviewGate_UEBACodec {
        return ReviewGate_UEBACodec.instance
    }
}

export class ReviewGate_JsonCodec {
    public encode(ctx: BaboonCodecContext, value: ReviewGate): unknown {
        if (this !== ReviewGate_JsonCodec.lazyInstance.value) {
          return ReviewGate_JsonCodec.lazyInstance.value.encode(ctx, value)
        }
    
        return {
            "taskId": value.taskId,
            "project": value.project === undefined ? null : value.project,
            "title": value.title,
            "lens": value.lens === undefined ? null : value.lens,
            "verdict": value.verdict === undefined ? null : value.verdict,
            "revisionReviewed": value.revisionReviewed === undefined ? null : value.revisionReviewed,
            "openBlockingFindings": value.openBlockingFindings.toString(),
        }
    }
    public decode(ctx: BaboonCodecContext, json: unknown): ReviewGate {
        if (this !== ReviewGate_JsonCodec .lazyInstance.value) {
            return ReviewGate_JsonCodec.lazyInstance.value.decode(ctx, json)
        }
    
        const obj = json as Record<string, unknown>;
        return new ReviewGate (
            obj["taskId"] as string,
            obj["project"] === undefined || obj["project"] === null ? undefined : obj["project"] === undefined || obj["project"] === null ? undefined : obj["project"] as string,
            obj["title"] as string,
            obj["lens"] === undefined || obj["lens"] === null ? undefined : obj["lens"] === undefined || obj["lens"] === null ? undefined : obj["lens"] as string,
            obj["verdict"] === undefined || obj["verdict"] === null ? undefined : obj["verdict"] === undefined || obj["verdict"] === null ? undefined : obj["verdict"] as string,
            obj["revisionReviewed"] === undefined || obj["revisionReviewed"] === null ? undefined : obj["revisionReviewed"] === undefined || obj["revisionReviewed"] === null ? undefined : obj["revisionReviewed"] as string,
            BaboonInt64.read(obj["openBlockingFindings"], "i64/u64"),
        )
    }

    public static readonly BaboonDomainVersion = '1.0.0'
    public baboonDomainVersion() {
        return ReviewGate_JsonCodec.BaboonDomainVersion
    }
    public static readonly BaboonDomainIdentifier = 'ori.api'
    public baboonDomainIdentifier() {
        return ReviewGate_JsonCodec.BaboonDomainIdentifier
    }
    public static readonly BaboonTypeIdentifier = 'ori.api/:#ReviewGate'
    public baboonTypeIdentifier() {
        return ReviewGate_JsonCodec.BaboonTypeIdentifier
    }

    public static lazyInstance = new Lazy(() => new ReviewGate_JsonCodec())
    public static get instance(): ReviewGate_JsonCodec {
        return ReviewGate_JsonCodec.lazyInstance.value
    }
}

export class ReviewGate_UEBACodec {
    public encode(ctx: BaboonCodecContext, value: ReviewGate, writer: BaboonBinWriter): void {
        if (this !== ReviewGate_UEBACodec.lazyInstance.value) {
            ReviewGate_UEBACodec.lazyInstance.value.encode(ctx, value, writer); return;
        }
    
        if (ctx.useIndices) {
            BinTools.writeByte(writer, 0x01);
            const buffer = new BaboonBinWriter();
            {
                const before = buffer.position();
                if (before > 2147483647) throw new BaboonEncoderFailure("UEBA index offset exceeds i32");
            BinTools.writeI32(writer, before);
                BinTools.writeString(buffer, value.taskId);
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
                BinTools.writeString(buffer, value.title);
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
                if (value.lens === undefined) {
                BinTools.writeByte(buffer, 0);
            } else {
                BinTools.writeByte(buffer, 1);
                BinTools.writeString(buffer, value.lens);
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
                if (value.verdict === undefined) {
                BinTools.writeByte(buffer, 0);
            } else {
                BinTools.writeByte(buffer, 1);
                BinTools.writeString(buffer, value.verdict);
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
                if (value.revisionReviewed === undefined) {
                BinTools.writeByte(buffer, 0);
            } else {
                BinTools.writeByte(buffer, 1);
                BinTools.writeString(buffer, value.revisionReviewed);
            }
                const after = buffer.position();
                const length = after - before;
                if (!(length >= 1)) throw new BaboonEncoderFailure("Invalid UEBA field length: " + length);
                if (!(length <= 2147483647)) throw new BaboonEncoderFailure("Invalid UEBA field length: " + length);
                BinTools.writeI32(writer, length);
            }
            {
                const before = buffer.position();
                
                BinTools.writeI64(buffer, value.openBlockingFindings);
                const after = buffer.position();
                const length = after - before;
                if (!(length === 8)) throw new BaboonEncoderFailure("Invalid UEBA field length: " + length);
                
            }
            writer.writeAll(buffer.toBytes());
        } else {
            BinTools.writeByte(writer, 0x00)
            BinTools.writeString(writer, value.taskId);
            if (value.project === undefined) {
                BinTools.writeByte(writer, 0);
            } else {
                BinTools.writeByte(writer, 1);
                BinTools.writeString(writer, value.project);
            }
            BinTools.writeString(writer, value.title);
            if (value.lens === undefined) {
                BinTools.writeByte(writer, 0);
            } else {
                BinTools.writeByte(writer, 1);
                BinTools.writeString(writer, value.lens);
            }
            if (value.verdict === undefined) {
                BinTools.writeByte(writer, 0);
            } else {
                BinTools.writeByte(writer, 1);
                BinTools.writeString(writer, value.verdict);
            }
            if (value.revisionReviewed === undefined) {
                BinTools.writeByte(writer, 0);
            } else {
                BinTools.writeByte(writer, 1);
                BinTools.writeString(writer, value.revisionReviewed);
            }
            BinTools.writeI64(writer, value.openBlockingFindings);
        }
    }
    
    public decode(ctx: BaboonCodecContext, reader: BaboonBinReader): ReviewGate {
        if (this !== ReviewGate_UEBACodec .lazyInstance.value) {
            return ReviewGate_UEBACodec.lazyInstance.value.decode(ctx, reader)
        }
    
        const indexCount = BinTools.consumeIndex(reader, 6);
        if (ctx.useIndices && indexCount !== 6) throw new BaboonDecoderFailure("Unexpected UEBA index count: " + indexCount);
        const taskId = BinTools.readString(reader);
        const project = (BinTools.readByte(reader) === 0 ? undefined : BinTools.readString(reader));
        const title = BinTools.readString(reader);
        const lens = (BinTools.readByte(reader) === 0 ? undefined : BinTools.readString(reader));
        const verdict = (BinTools.readByte(reader) === 0 ? undefined : BinTools.readString(reader));
        const revisionReviewed = (BinTools.readByte(reader) === 0 ? undefined : BinTools.readString(reader));
        const openBlockingFindings = BinTools.readI64(reader);
        return new ReviewGate(
            taskId,
            project,
            title,
            lens,
            verdict,
            revisionReviewed,
            openBlockingFindings,
        );
    }

    public static readonly BaboonDomainVersion = '1.0.0'
    public baboonDomainVersion() {
        return ReviewGate_UEBACodec.BaboonDomainVersion
    }
    public static readonly BaboonDomainIdentifier = 'ori.api'
    public baboonDomainIdentifier() {
        return ReviewGate_UEBACodec.BaboonDomainIdentifier
    }
    public static readonly BaboonTypeIdentifier = 'ori.api/:#ReviewGate'
    public baboonTypeIdentifier() {
        return ReviewGate_UEBACodec.BaboonTypeIdentifier
    }

    public static lazyInstance = new Lazy(() => new ReviewGate_UEBACodec())
    public static get instance(): ReviewGate_UEBACodec {
        return ReviewGate_UEBACodec.lazyInstance.value
    }
}