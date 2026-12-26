import {type BaboonGeneratedLatest} from '../../BaboonSharedRuntime'
import {BaboonBinReader, BaboonBinWriter, BaboonCodecContext, BaboonDecoderFailure, BaboonEncoderFailure, BaboonInt64, BinTools, Lazy} from '../../BaboonSharedRuntime'
import {TaskRef, TaskRef_JsonCodec, TaskRef_UEBACodec} from './TaskRef'

export class AttentionItem implements BaboonGeneratedLatest {
    private readonly _lens: string | undefined;
    private readonly _verdict: string | undefined;
    private readonly _revisionReviewed: string | undefined;
    private readonly _project: string;
    private readonly _id: string;
    private readonly _type: string;
    private readonly _title: string;
    private readonly _status: string;
    private readonly _severity: string | undefined;
    private readonly _root: TaskRef;
    private readonly _ancestors: Array<TaskRef> | undefined;
    private readonly _ancestorsOmitted: bigint | undefined;
    private readonly _reason: string | undefined;
    private readonly _recordedAt: string | undefined;
    private readonly _flowState: string | undefined;
    private readonly _waitKey: string | undefined;

    constructor(lens: string | undefined, verdict: string | undefined, revisionReviewed: string | undefined, project: string, id: string, type_: string, title: string, status: string, severity: string | undefined, root: TaskRef, ancestors: Array<TaskRef> | undefined, ancestorsOmitted: bigint | undefined, reason: string | undefined, recordedAt: string | undefined, flowState: string | undefined, waitKey: string | undefined) {
        this._lens = lens
        this._verdict = verdict
        this._revisionReviewed = revisionReviewed
        this._project = project
        this._id = id
        this._type = type_
        this._title = title
        this._status = status
        this._severity = severity
        this._root = root
        this._ancestors = ancestors
        this._ancestorsOmitted = ancestorsOmitted
        this._reason = reason
        this._recordedAt = recordedAt
        this._flowState = flowState
        this._waitKey = waitKey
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
    public get project(): string {
        return this._project;
    }
    public get id(): string {
        return this._id;
    }
    public get type_(): string {
        return this._type;
    }
    public get title(): string {
        return this._title;
    }
    public get status(): string {
        return this._status;
    }
    public get severity(): string | undefined {
        return this._severity;
    }
    public get root(): TaskRef {
        return this._root;
    }
    public get ancestors(): Array<TaskRef> | undefined {
        return this._ancestors;
    }
    public get ancestorsOmitted(): bigint | undefined {
        return this._ancestorsOmitted;
    }
    public get reason(): string | undefined {
        return this._reason;
    }
    public get recordedAt(): string | undefined {
        return this._recordedAt;
    }
    public get flowState(): string | undefined {
        return this._flowState;
    }
    public get waitKey(): string | undefined {
        return this._waitKey;
    }

    public toJSON(): Record<string, unknown> {
        return {
            lens: this._lens !== undefined ? this._lens : undefined,
            verdict: this._verdict !== undefined ? this._verdict : undefined,
            revisionReviewed: this._revisionReviewed !== undefined ? this._revisionReviewed : undefined,
            project: this._project,
            id: this._id,
            type: this._type,
            title: this._title,
            status: this._status,
            severity: this._severity !== undefined ? this._severity : undefined,
            root: this._root,
            ancestors: this._ancestors !== undefined ? this._ancestors : undefined,
            ancestorsOmitted: this._ancestorsOmitted !== undefined ? this._ancestorsOmitted : undefined,
            reason: this._reason !== undefined ? this._reason : undefined,
            recordedAt: this._recordedAt !== undefined ? this._recordedAt : undefined,
            flowState: this._flowState !== undefined ? this._flowState : undefined,
            waitKey: this._waitKey !== undefined ? this._waitKey : undefined
        };
    }

    public with(overrides: {lens?: string | undefined; verdict?: string | undefined; revisionReviewed?: string | undefined; project?: string; id?: string; type?: string; title?: string; status?: string; severity?: string | undefined; root?: TaskRef; ancestors?: Array<TaskRef> | undefined; ancestorsOmitted?: bigint | undefined; reason?: string | undefined; recordedAt?: string | undefined; flowState?: string | undefined; waitKey?: string | undefined}): AttentionItem {
        return new AttentionItem(
            'lens' in overrides ? overrides.lens! : this._lens,
            'verdict' in overrides ? overrides.verdict! : this._verdict,
            'revisionReviewed' in overrides ? overrides.revisionReviewed! : this._revisionReviewed,
            'project' in overrides ? overrides.project! : this._project,
            'id' in overrides ? overrides.id! : this._id,
            'type' in overrides ? overrides.type! : this._type,
            'title' in overrides ? overrides.title! : this._title,
            'status' in overrides ? overrides.status! : this._status,
            'severity' in overrides ? overrides.severity! : this._severity,
            'root' in overrides ? overrides.root! : this._root,
            'ancestors' in overrides ? overrides.ancestors! : this._ancestors,
            'ancestorsOmitted' in overrides ? overrides.ancestorsOmitted! : this._ancestorsOmitted,
            'reason' in overrides ? overrides.reason! : this._reason,
            'recordedAt' in overrides ? overrides.recordedAt! : this._recordedAt,
            'flowState' in overrides ? overrides.flowState! : this._flowState,
            'waitKey' in overrides ? overrides.waitKey! : this._waitKey
        );
    }

    public static fromPlain(obj: {lens: string | undefined; verdict: string | undefined; revisionReviewed: string | undefined; project: string; id: string; type: string; title: string; status: string; severity: string | undefined; root: TaskRef; ancestors: Array<TaskRef> | undefined; ancestorsOmitted: bigint | undefined; reason: string | undefined; recordedAt: string | undefined; flowState: string | undefined; waitKey: string | undefined}): AttentionItem {
        return new AttentionItem(
            obj.lens,
            obj.verdict,
            obj.revisionReviewed,
            obj.project,
            obj.id,
            obj.type,
            obj.title,
            obj.status,
            obj.severity,
            obj.root,
            obj.ancestors,
            obj.ancestorsOmitted,
            obj.reason,
            obj.recordedAt,
            obj.flowState,
            obj.waitKey
        );
    }

    public static readonly BaboonDomainVersion = '1.0.0'
    public baboonDomainVersion() {
        return AttentionItem.BaboonDomainVersion
    }
    public static readonly BaboonDomainIdentifier = 'ori.api'
    public baboonDomainIdentifier() {
        return AttentionItem.BaboonDomainIdentifier
    }
    public static readonly BaboonTypeIdentifier = 'ori.api/:#AttentionItem'
    public baboonTypeIdentifier() {
        return AttentionItem.BaboonTypeIdentifier
    }
    public static readonly BaboonSameInVersions = ["1.0.0"]
    public baboonSameInVersions() {
        return AttentionItem.BaboonSameInVersions
    }
    public static readonly BaboonForwardReadable: { readonly [version: string]: string } = { "1.0.0": "identical" }
    public baboonForwardReadable() {
        return AttentionItem.BaboonForwardReadable
    }
    public static readonly BaboonMinReaderVersions: { readonly [tier: string]: string } = { "json-additive": "1.0.0", "prefix-compact": "1.0.0", "prefix-any-mode": "1.0.0", "identical": "1.0.0" }
    public baboonMinReaderVersions() {
        return AttentionItem.BaboonMinReaderVersions
    }
    public static jsonCodec(): AttentionItem_JsonCodec {
        return AttentionItem_JsonCodec.instance
    }
    public static binCodec(): AttentionItem_UEBACodec {
        return AttentionItem_UEBACodec.instance
    }
}

export class AttentionItem_JsonCodec {
    public encode(ctx: BaboonCodecContext, value: AttentionItem): unknown {
        if (this !== AttentionItem_JsonCodec.lazyInstance.value) {
          return AttentionItem_JsonCodec.lazyInstance.value.encode(ctx, value)
        }
    
        return {
            "lens": value.lens === undefined ? null : value.lens,
            "verdict": value.verdict === undefined ? null : value.verdict,
            "revisionReviewed": value.revisionReviewed === undefined ? null : value.revisionReviewed,
            "project": value.project,
            "id": value.id,
            "type": value.type_,
            "title": value.title,
            "status": value.status,
            "severity": value.severity === undefined ? null : value.severity,
            "root": TaskRef_JsonCodec.instance.encode(BaboonCodecContext.Default, value.root),
            "ancestors": value.ancestors === undefined ? null : Array.from(value.ancestors).map(item => TaskRef_JsonCodec.instance.encode(BaboonCodecContext.Default, item)),
            "ancestorsOmitted": value.ancestorsOmitted === undefined ? null : value.ancestorsOmitted.toString(),
            "reason": value.reason === undefined ? null : value.reason,
            "recordedAt": value.recordedAt === undefined ? null : value.recordedAt,
            "flowState": value.flowState === undefined ? null : value.flowState,
            "waitKey": value.waitKey === undefined ? null : value.waitKey,
        }
    }
    public decode(ctx: BaboonCodecContext, json: unknown): AttentionItem {
        if (this !== AttentionItem_JsonCodec .lazyInstance.value) {
            return AttentionItem_JsonCodec.lazyInstance.value.decode(ctx, json)
        }
    
        const obj = json as Record<string, unknown>;
        return new AttentionItem (
            obj["lens"] === undefined || obj["lens"] === null ? undefined : obj["lens"] === undefined || obj["lens"] === null ? undefined : obj["lens"] as string,
            obj["verdict"] === undefined || obj["verdict"] === null ? undefined : obj["verdict"] === undefined || obj["verdict"] === null ? undefined : obj["verdict"] as string,
            obj["revisionReviewed"] === undefined || obj["revisionReviewed"] === null ? undefined : obj["revisionReviewed"] === undefined || obj["revisionReviewed"] === null ? undefined : obj["revisionReviewed"] as string,
            obj["project"] as string,
            obj["id"] as string,
            obj["type"] as string,
            obj["title"] as string,
            obj["status"] as string,
            obj["severity"] === undefined || obj["severity"] === null ? undefined : obj["severity"] === undefined || obj["severity"] === null ? undefined : obj["severity"] as string,
            TaskRef_JsonCodec.instance.decode(BaboonCodecContext.Default, obj["root"]),
            obj["ancestors"] === undefined || obj["ancestors"] === null ? undefined : obj["ancestors"] === undefined || obj["ancestors"] === null ? undefined : (obj["ancestors"] as unknown[]).map(item => TaskRef_JsonCodec.instance.decode(BaboonCodecContext.Default, item)),
            obj["ancestorsOmitted"] === undefined || obj["ancestorsOmitted"] === null ? undefined : obj["ancestorsOmitted"] === undefined || obj["ancestorsOmitted"] === null ? undefined : BaboonInt64.read(obj["ancestorsOmitted"], "i64/u64"),
            obj["reason"] === undefined || obj["reason"] === null ? undefined : obj["reason"] === undefined || obj["reason"] === null ? undefined : obj["reason"] as string,
            obj["recordedAt"] === undefined || obj["recordedAt"] === null ? undefined : obj["recordedAt"] === undefined || obj["recordedAt"] === null ? undefined : obj["recordedAt"] as string,
            obj["flowState"] === undefined || obj["flowState"] === null ? undefined : obj["flowState"] === undefined || obj["flowState"] === null ? undefined : obj["flowState"] as string,
            obj["waitKey"] === undefined || obj["waitKey"] === null ? undefined : obj["waitKey"] === undefined || obj["waitKey"] === null ? undefined : obj["waitKey"] as string,
        )
    }

    public static readonly BaboonDomainVersion = '1.0.0'
    public baboonDomainVersion() {
        return AttentionItem_JsonCodec.BaboonDomainVersion
    }
    public static readonly BaboonDomainIdentifier = 'ori.api'
    public baboonDomainIdentifier() {
        return AttentionItem_JsonCodec.BaboonDomainIdentifier
    }
    public static readonly BaboonTypeIdentifier = 'ori.api/:#AttentionItem'
    public baboonTypeIdentifier() {
        return AttentionItem_JsonCodec.BaboonTypeIdentifier
    }

    public static lazyInstance = new Lazy(() => new AttentionItem_JsonCodec())
    public static get instance(): AttentionItem_JsonCodec {
        return AttentionItem_JsonCodec.lazyInstance.value
    }
}

export class AttentionItem_UEBACodec {
    public encode(ctx: BaboonCodecContext, value: AttentionItem, writer: BaboonBinWriter): void {
        if (this !== AttentionItem_UEBACodec.lazyInstance.value) {
            AttentionItem_UEBACodec.lazyInstance.value.encode(ctx, value, writer); return;
        }
    
        if (ctx.useIndices) {
            BinTools.writeByte(writer, 0x01);
            const buffer = new BaboonBinWriter();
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
                BinTools.writeString(buffer, value.type_);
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
                TaskRef_UEBACodec.instance.encode(ctx, value.root, buffer);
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
                if (value.ancestors === undefined) {
                BinTools.writeByte(buffer, 0);
            } else {
                BinTools.writeByte(buffer, 1);
                BinTools.writeI32(buffer, Array.from(value.ancestors).length);
                for (const item of value.ancestors) {
                    TaskRef_UEBACodec.instance.encode(ctx, item, buffer);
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
                if (value.ancestorsOmitted === undefined) {
                BinTools.writeByte(buffer, 0);
            } else {
                BinTools.writeByte(buffer, 1);
                BinTools.writeI64(buffer, value.ancestorsOmitted);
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
                if (value.reason === undefined) {
                BinTools.writeByte(buffer, 0);
            } else {
                BinTools.writeByte(buffer, 1);
                BinTools.writeString(buffer, value.reason);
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
                if (value.recordedAt === undefined) {
                BinTools.writeByte(buffer, 0);
            } else {
                BinTools.writeByte(buffer, 1);
                BinTools.writeString(buffer, value.recordedAt);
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
                if (value.flowState === undefined) {
                BinTools.writeByte(buffer, 0);
            } else {
                BinTools.writeByte(buffer, 1);
                BinTools.writeString(buffer, value.flowState);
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
                if (value.waitKey === undefined) {
                BinTools.writeByte(buffer, 0);
            } else {
                BinTools.writeByte(buffer, 1);
                BinTools.writeString(buffer, value.waitKey);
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
            BinTools.writeString(writer, value.project);
            BinTools.writeString(writer, value.id);
            BinTools.writeString(writer, value.type_);
            BinTools.writeString(writer, value.title);
            BinTools.writeString(writer, value.status);
            if (value.severity === undefined) {
                BinTools.writeByte(writer, 0);
            } else {
                BinTools.writeByte(writer, 1);
                BinTools.writeString(writer, value.severity);
            }
            TaskRef_UEBACodec.instance.encode(ctx, value.root, writer);
            if (value.ancestors === undefined) {
                BinTools.writeByte(writer, 0);
            } else {
                BinTools.writeByte(writer, 1);
                BinTools.writeI32(writer, Array.from(value.ancestors).length);
                for (const item of value.ancestors) {
                    TaskRef_UEBACodec.instance.encode(ctx, item, writer);
                }
            }
            if (value.ancestorsOmitted === undefined) {
                BinTools.writeByte(writer, 0);
            } else {
                BinTools.writeByte(writer, 1);
                BinTools.writeI64(writer, value.ancestorsOmitted);
            }
            if (value.reason === undefined) {
                BinTools.writeByte(writer, 0);
            } else {
                BinTools.writeByte(writer, 1);
                BinTools.writeString(writer, value.reason);
            }
            if (value.recordedAt === undefined) {
                BinTools.writeByte(writer, 0);
            } else {
                BinTools.writeByte(writer, 1);
                BinTools.writeString(writer, value.recordedAt);
            }
            if (value.flowState === undefined) {
                BinTools.writeByte(writer, 0);
            } else {
                BinTools.writeByte(writer, 1);
                BinTools.writeString(writer, value.flowState);
            }
            if (value.waitKey === undefined) {
                BinTools.writeByte(writer, 0);
            } else {
                BinTools.writeByte(writer, 1);
                BinTools.writeString(writer, value.waitKey);
            }
        }
    }
    
    public decode(ctx: BaboonCodecContext, reader: BaboonBinReader): AttentionItem {
        if (this !== AttentionItem_UEBACodec .lazyInstance.value) {
            return AttentionItem_UEBACodec.lazyInstance.value.decode(ctx, reader)
        }
    
        const indexCount = BinTools.consumeIndex(reader, 16);
        if (ctx.useIndices && indexCount !== 16) throw new BaboonDecoderFailure("Unexpected UEBA index count: " + indexCount);
        const lens = (BinTools.readByte(reader) === 0 ? undefined : BinTools.readString(reader));
        const verdict = (BinTools.readByte(reader) === 0 ? undefined : BinTools.readString(reader));
        const revisionReviewed = (BinTools.readByte(reader) === 0 ? undefined : BinTools.readString(reader));
        const project = BinTools.readString(reader);
        const id = BinTools.readString(reader);
        const type_ = BinTools.readString(reader);
        const title = BinTools.readString(reader);
        const status = BinTools.readString(reader);
        const severity = (BinTools.readByte(reader) === 0 ? undefined : BinTools.readString(reader));
        const root = TaskRef_UEBACodec.instance.decode(ctx, reader);
        const ancestors = (BinTools.readByte(reader) === 0 ? undefined : Array.from({ length: BinTools.readI32(reader) }, () => TaskRef_UEBACodec.instance.decode(ctx, reader)));
        const ancestorsOmitted = (BinTools.readByte(reader) === 0 ? undefined : BinTools.readI64(reader));
        const reason = (BinTools.readByte(reader) === 0 ? undefined : BinTools.readString(reader));
        const recordedAt = (BinTools.readByte(reader) === 0 ? undefined : BinTools.readString(reader));
        const flowState = (BinTools.readByte(reader) === 0 ? undefined : BinTools.readString(reader));
        const waitKey = (BinTools.readByte(reader) === 0 ? undefined : BinTools.readString(reader));
        return new AttentionItem(
            lens,
            verdict,
            revisionReviewed,
            project,
            id,
            type_,
            title,
            status,
            severity,
            root,
            ancestors,
            ancestorsOmitted,
            reason,
            recordedAt,
            flowState,
            waitKey,
        );
    }

    public static readonly BaboonDomainVersion = '1.0.0'
    public baboonDomainVersion() {
        return AttentionItem_UEBACodec.BaboonDomainVersion
    }
    public static readonly BaboonDomainIdentifier = 'ori.api'
    public baboonDomainIdentifier() {
        return AttentionItem_UEBACodec.BaboonDomainIdentifier
    }
    public static readonly BaboonTypeIdentifier = 'ori.api/:#AttentionItem'
    public baboonTypeIdentifier() {
        return AttentionItem_UEBACodec.BaboonTypeIdentifier
    }

    public static lazyInstance = new Lazy(() => new AttentionItem_UEBACodec())
    public static get instance(): AttentionItem_UEBACodec {
        return AttentionItem_UEBACodec.lazyInstance.value
    }
}