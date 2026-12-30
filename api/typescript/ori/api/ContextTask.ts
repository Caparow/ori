import {type BaboonGeneratedLatest} from '../../BaboonSharedRuntime'
import {BaboonBinReader, BaboonBinWriter, BaboonCodecContext, BaboonDecoderFailure, BaboonEncoderFailure, BaboonInt64, BinTools, Lazy} from '../../BaboonSharedRuntime'
import {Continuation, Continuation_JsonCodec, Continuation_UEBACodec} from './Continuation'

export class ContextTask implements BaboonGeneratedLatest {
    private readonly _id: string;
    private readonly _parent: string | undefined;
    private readonly _rootId: string;
    private readonly _type: string;
    private readonly _title: string;
    private readonly _status: string;
    private readonly _historical: boolean;
    private readonly _archived: boolean;
    private readonly _revision: bigint;
    private readonly _desc: string | undefined;
    private readonly _requirements: Array<string> | undefined;
    private readonly _acceptance: string | undefined;
    private readonly _assignee: string | undefined;
    private readonly _next: string | undefined;
    private readonly _workingRevision: string | undefined;
    private readonly _lens: string | undefined;
    private readonly _verdict: string | undefined;
    private readonly _revisionReviewed: string | undefined;
    private readonly _reason: string | undefined;
    private readonly _recordedAt: string | undefined;
    private readonly _reasonTruncated: boolean;
    private readonly _continuations: Array<Continuation> | undefined;

    constructor(id: string, parent: string | undefined, rootId: string, type_: string, title: string, status: string, historical: boolean, archived: boolean, revision: bigint, desc: string | undefined, requirements: Array<string> | undefined, acceptance: string | undefined, assignee: string | undefined, next: string | undefined, workingRevision: string | undefined, lens: string | undefined, verdict: string | undefined, revisionReviewed: string | undefined, reason: string | undefined, recordedAt: string | undefined, reasonTruncated: boolean, continuations: Array<Continuation> | undefined) {
        this._id = id
        this._parent = parent
        this._rootId = rootId
        this._type = type_
        this._title = title
        this._status = status
        this._historical = historical
        this._archived = archived
        this._revision = revision
        this._desc = desc
        this._requirements = requirements
        this._acceptance = acceptance
        this._assignee = assignee
        this._next = next
        this._workingRevision = workingRevision
        this._lens = lens
        this._verdict = verdict
        this._revisionReviewed = revisionReviewed
        this._reason = reason
        this._recordedAt = recordedAt
        this._reasonTruncated = reasonTruncated
        this._continuations = continuations
    }

    public get id(): string {
        return this._id;
    }
    public get parent(): string | undefined {
        return this._parent;
    }
    public get rootId(): string {
        return this._rootId;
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
    public get historical(): boolean {
        return this._historical;
    }
    public get archived(): boolean {
        return this._archived;
    }
    public get revision(): bigint {
        return this._revision;
    }
    public get desc(): string | undefined {
        return this._desc;
    }
    public get requirements(): Array<string> | undefined {
        return this._requirements;
    }
    public get acceptance(): string | undefined {
        return this._acceptance;
    }
    public get assignee(): string | undefined {
        return this._assignee;
    }
    public get next(): string | undefined {
        return this._next;
    }
    public get workingRevision(): string | undefined {
        return this._workingRevision;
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
    public get reason(): string | undefined {
        return this._reason;
    }
    public get recordedAt(): string | undefined {
        return this._recordedAt;
    }
    public get reasonTruncated(): boolean {
        return this._reasonTruncated;
    }
    public get continuations(): Array<Continuation> | undefined {
        return this._continuations;
    }

    public toJSON(): Record<string, unknown> {
        return {
            id: this._id,
            parent: this._parent !== undefined ? this._parent : undefined,
            rootId: this._rootId,
            type: this._type,
            title: this._title,
            status: this._status,
            historical: this._historical,
            archived: this._archived,
            revision: this._revision,
            desc: this._desc !== undefined ? this._desc : undefined,
            requirements: this._requirements !== undefined ? this._requirements : undefined,
            acceptance: this._acceptance !== undefined ? this._acceptance : undefined,
            assignee: this._assignee !== undefined ? this._assignee : undefined,
            next: this._next !== undefined ? this._next : undefined,
            workingRevision: this._workingRevision !== undefined ? this._workingRevision : undefined,
            lens: this._lens !== undefined ? this._lens : undefined,
            verdict: this._verdict !== undefined ? this._verdict : undefined,
            revisionReviewed: this._revisionReviewed !== undefined ? this._revisionReviewed : undefined,
            reason: this._reason !== undefined ? this._reason : undefined,
            recordedAt: this._recordedAt !== undefined ? this._recordedAt : undefined,
            reasonTruncated: this._reasonTruncated,
            continuations: this._continuations !== undefined ? this._continuations : undefined
        };
    }

    public with(overrides: {id?: string; parent?: string | undefined; rootId?: string; type?: string; title?: string; status?: string; historical?: boolean; archived?: boolean; revision?: bigint; desc?: string | undefined; requirements?: Array<string> | undefined; acceptance?: string | undefined; assignee?: string | undefined; next?: string | undefined; workingRevision?: string | undefined; lens?: string | undefined; verdict?: string | undefined; revisionReviewed?: string | undefined; reason?: string | undefined; recordedAt?: string | undefined; reasonTruncated?: boolean; continuations?: Array<Continuation> | undefined}): ContextTask {
        return new ContextTask(
            'id' in overrides ? overrides.id! : this._id,
            'parent' in overrides ? overrides.parent! : this._parent,
            'rootId' in overrides ? overrides.rootId! : this._rootId,
            'type' in overrides ? overrides.type! : this._type,
            'title' in overrides ? overrides.title! : this._title,
            'status' in overrides ? overrides.status! : this._status,
            'historical' in overrides ? overrides.historical! : this._historical,
            'archived' in overrides ? overrides.archived! : this._archived,
            'revision' in overrides ? overrides.revision! : this._revision,
            'desc' in overrides ? overrides.desc! : this._desc,
            'requirements' in overrides ? overrides.requirements! : this._requirements,
            'acceptance' in overrides ? overrides.acceptance! : this._acceptance,
            'assignee' in overrides ? overrides.assignee! : this._assignee,
            'next' in overrides ? overrides.next! : this._next,
            'workingRevision' in overrides ? overrides.workingRevision! : this._workingRevision,
            'lens' in overrides ? overrides.lens! : this._lens,
            'verdict' in overrides ? overrides.verdict! : this._verdict,
            'revisionReviewed' in overrides ? overrides.revisionReviewed! : this._revisionReviewed,
            'reason' in overrides ? overrides.reason! : this._reason,
            'recordedAt' in overrides ? overrides.recordedAt! : this._recordedAt,
            'reasonTruncated' in overrides ? overrides.reasonTruncated! : this._reasonTruncated,
            'continuations' in overrides ? overrides.continuations! : this._continuations
        );
    }

    public static fromPlain(obj: {id: string; parent: string | undefined; rootId: string; type: string; title: string; status: string; historical: boolean; archived: boolean; revision: bigint; desc: string | undefined; requirements: Array<string> | undefined; acceptance: string | undefined; assignee: string | undefined; next: string | undefined; workingRevision: string | undefined; lens: string | undefined; verdict: string | undefined; revisionReviewed: string | undefined; reason: string | undefined; recordedAt: string | undefined; reasonTruncated: boolean; continuations: Array<Continuation> | undefined}): ContextTask {
        return new ContextTask(
            obj.id,
            obj.parent,
            obj.rootId,
            obj.type,
            obj.title,
            obj.status,
            obj.historical,
            obj.archived,
            obj.revision,
            obj.desc,
            obj.requirements,
            obj.acceptance,
            obj.assignee,
            obj.next,
            obj.workingRevision,
            obj.lens,
            obj.verdict,
            obj.revisionReviewed,
            obj.reason,
            obj.recordedAt,
            obj.reasonTruncated,
            obj.continuations
        );
    }

    public static readonly BaboonDomainVersion = '1.0.0'
    public baboonDomainVersion() {
        return ContextTask.BaboonDomainVersion
    }
    public static readonly BaboonDomainIdentifier = 'ori.api'
    public baboonDomainIdentifier() {
        return ContextTask.BaboonDomainIdentifier
    }
    public static readonly BaboonTypeIdentifier = 'ori.api/:#ContextTask'
    public baboonTypeIdentifier() {
        return ContextTask.BaboonTypeIdentifier
    }
    public static readonly BaboonSameInVersions = ["1.0.0"]
    public baboonSameInVersions() {
        return ContextTask.BaboonSameInVersions
    }
    public static readonly BaboonForwardReadable: { readonly [version: string]: string } = { "1.0.0": "identical" }
    public baboonForwardReadable() {
        return ContextTask.BaboonForwardReadable
    }
    public static readonly BaboonMinReaderVersions: { readonly [tier: string]: string } = { "json-additive": "1.0.0", "prefix-compact": "1.0.0", "prefix-any-mode": "1.0.0", "identical": "1.0.0" }
    public baboonMinReaderVersions() {
        return ContextTask.BaboonMinReaderVersions
    }
    public static jsonCodec(): ContextTask_JsonCodec {
        return ContextTask_JsonCodec.instance
    }
    public static binCodec(): ContextTask_UEBACodec {
        return ContextTask_UEBACodec.instance
    }
}

export class ContextTask_JsonCodec {
    public encode(ctx: BaboonCodecContext, value: ContextTask): unknown {
        if (this !== ContextTask_JsonCodec.lazyInstance.value) {
          return ContextTask_JsonCodec.lazyInstance.value.encode(ctx, value)
        }
    
        return {
            "id": value.id,
            "parent": value.parent === undefined ? null : value.parent,
            "rootId": value.rootId,
            "type": value.type_,
            "title": value.title,
            "status": value.status,
            "historical": value.historical,
            "archived": value.archived,
            "revision": value.revision.toString(),
            "desc": value.desc === undefined ? null : value.desc,
            "requirements": value.requirements === undefined ? null : Array.from(value.requirements),
            "acceptance": value.acceptance === undefined ? null : value.acceptance,
            "assignee": value.assignee === undefined ? null : value.assignee,
            "next": value.next === undefined ? null : value.next,
            "workingRevision": value.workingRevision === undefined ? null : value.workingRevision,
            "lens": value.lens === undefined ? null : value.lens,
            "verdict": value.verdict === undefined ? null : value.verdict,
            "revisionReviewed": value.revisionReviewed === undefined ? null : value.revisionReviewed,
            "reason": value.reason === undefined ? null : value.reason,
            "recordedAt": value.recordedAt === undefined ? null : value.recordedAt,
            "reasonTruncated": value.reasonTruncated,
            "continuations": value.continuations === undefined ? null : Array.from(value.continuations).map(item => Continuation_JsonCodec.instance.encode(BaboonCodecContext.Default, item)),
        }
    }
    public decode(ctx: BaboonCodecContext, json: unknown): ContextTask {
        if (this !== ContextTask_JsonCodec .lazyInstance.value) {
            return ContextTask_JsonCodec.lazyInstance.value.decode(ctx, json)
        }
    
        const obj = json as Record<string, unknown>;
        return new ContextTask (
            obj["id"] as string,
            obj["parent"] === undefined || obj["parent"] === null ? undefined : obj["parent"] === undefined || obj["parent"] === null ? undefined : obj["parent"] as string,
            obj["rootId"] as string,
            obj["type"] as string,
            obj["title"] as string,
            obj["status"] as string,
            obj["historical"] as boolean,
            obj["archived"] as boolean,
            BaboonInt64.read(obj["revision"], "i64/u64"),
            obj["desc"] === undefined || obj["desc"] === null ? undefined : obj["desc"] === undefined || obj["desc"] === null ? undefined : obj["desc"] as string,
            obj["requirements"] === undefined || obj["requirements"] === null ? undefined : obj["requirements"] === undefined || obj["requirements"] === null ? undefined : (obj["requirements"] as unknown[]).map(item => item as string),
            obj["acceptance"] === undefined || obj["acceptance"] === null ? undefined : obj["acceptance"] === undefined || obj["acceptance"] === null ? undefined : obj["acceptance"] as string,
            obj["assignee"] === undefined || obj["assignee"] === null ? undefined : obj["assignee"] === undefined || obj["assignee"] === null ? undefined : obj["assignee"] as string,
            obj["next"] === undefined || obj["next"] === null ? undefined : obj["next"] === undefined || obj["next"] === null ? undefined : obj["next"] as string,
            obj["workingRevision"] === undefined || obj["workingRevision"] === null ? undefined : obj["workingRevision"] === undefined || obj["workingRevision"] === null ? undefined : obj["workingRevision"] as string,
            obj["lens"] === undefined || obj["lens"] === null ? undefined : obj["lens"] === undefined || obj["lens"] === null ? undefined : obj["lens"] as string,
            obj["verdict"] === undefined || obj["verdict"] === null ? undefined : obj["verdict"] === undefined || obj["verdict"] === null ? undefined : obj["verdict"] as string,
            obj["revisionReviewed"] === undefined || obj["revisionReviewed"] === null ? undefined : obj["revisionReviewed"] === undefined || obj["revisionReviewed"] === null ? undefined : obj["revisionReviewed"] as string,
            obj["reason"] === undefined || obj["reason"] === null ? undefined : obj["reason"] === undefined || obj["reason"] === null ? undefined : obj["reason"] as string,
            obj["recordedAt"] === undefined || obj["recordedAt"] === null ? undefined : obj["recordedAt"] === undefined || obj["recordedAt"] === null ? undefined : obj["recordedAt"] as string,
            obj["reasonTruncated"] as boolean,
            obj["continuations"] === undefined || obj["continuations"] === null ? undefined : obj["continuations"] === undefined || obj["continuations"] === null ? undefined : (obj["continuations"] as unknown[]).map(item => Continuation_JsonCodec.instance.decode(BaboonCodecContext.Default, item)),
        )
    }

    public static readonly BaboonDomainVersion = '1.0.0'
    public baboonDomainVersion() {
        return ContextTask_JsonCodec.BaboonDomainVersion
    }
    public static readonly BaboonDomainIdentifier = 'ori.api'
    public baboonDomainIdentifier() {
        return ContextTask_JsonCodec.BaboonDomainIdentifier
    }
    public static readonly BaboonTypeIdentifier = 'ori.api/:#ContextTask'
    public baboonTypeIdentifier() {
        return ContextTask_JsonCodec.BaboonTypeIdentifier
    }

    public static lazyInstance = new Lazy(() => new ContextTask_JsonCodec())
    public static get instance(): ContextTask_JsonCodec {
        return ContextTask_JsonCodec.lazyInstance.value
    }
}

export class ContextTask_UEBACodec {
    public encode(ctx: BaboonCodecContext, value: ContextTask, writer: BaboonBinWriter): void {
        if (this !== ContextTask_UEBACodec.lazyInstance.value) {
            ContextTask_UEBACodec.lazyInstance.value.encode(ctx, value, writer); return;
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
                if (before > 2147483647) throw new BaboonEncoderFailure("UEBA index offset exceeds i32");
            BinTools.writeI32(writer, before);
                if (value.parent === undefined) {
                BinTools.writeByte(buffer, 0);
            } else {
                BinTools.writeByte(buffer, 1);
                BinTools.writeString(buffer, value.parent);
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
                BinTools.writeString(buffer, value.rootId);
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
                
                BinTools.writeBool(buffer, value.historical);
                const after = buffer.position();
                const length = after - before;
                if (!(length === 1)) throw new BaboonEncoderFailure("Invalid UEBA field length: " + length);
                
            }
            {
                const before = buffer.position();
                
                BinTools.writeBool(buffer, value.archived);
                const after = buffer.position();
                const length = after - before;
                if (!(length === 1)) throw new BaboonEncoderFailure("Invalid UEBA field length: " + length);
                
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
                if (value.desc === undefined) {
                BinTools.writeByte(buffer, 0);
            } else {
                BinTools.writeByte(buffer, 1);
                BinTools.writeString(buffer, value.desc);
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
                if (value.requirements === undefined) {
                BinTools.writeByte(buffer, 0);
            } else {
                BinTools.writeByte(buffer, 1);
                BinTools.writeI32(buffer, Array.from(value.requirements).length);
                for (const item of value.requirements) {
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
                if (value.acceptance === undefined) {
                BinTools.writeByte(buffer, 0);
            } else {
                BinTools.writeByte(buffer, 1);
                BinTools.writeString(buffer, value.acceptance);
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
                if (value.assignee === undefined) {
                BinTools.writeByte(buffer, 0);
            } else {
                BinTools.writeByte(buffer, 1);
                BinTools.writeString(buffer, value.assignee);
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
                if (value.next === undefined) {
                BinTools.writeByte(buffer, 0);
            } else {
                BinTools.writeByte(buffer, 1);
                BinTools.writeString(buffer, value.next);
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
                if (value.workingRevision === undefined) {
                BinTools.writeByte(buffer, 0);
            } else {
                BinTools.writeByte(buffer, 1);
                BinTools.writeString(buffer, value.workingRevision);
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
                
                BinTools.writeBool(buffer, value.reasonTruncated);
                const after = buffer.position();
                const length = after - before;
                if (!(length === 1)) throw new BaboonEncoderFailure("Invalid UEBA field length: " + length);
                
            }
            {
                const before = buffer.position();
                if (before > 2147483647) throw new BaboonEncoderFailure("UEBA index offset exceeds i32");
            BinTools.writeI32(writer, before);
                if (value.continuations === undefined) {
                BinTools.writeByte(buffer, 0);
            } else {
                BinTools.writeByte(buffer, 1);
                BinTools.writeI32(buffer, Array.from(value.continuations).length);
                for (const item of value.continuations) {
                    Continuation_UEBACodec.instance.encode(ctx, item, buffer);
                }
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
            BinTools.writeString(writer, value.id);
            if (value.parent === undefined) {
                BinTools.writeByte(writer, 0);
            } else {
                BinTools.writeByte(writer, 1);
                BinTools.writeString(writer, value.parent);
            }
            BinTools.writeString(writer, value.rootId);
            BinTools.writeString(writer, value.type_);
            BinTools.writeString(writer, value.title);
            BinTools.writeString(writer, value.status);
            BinTools.writeBool(writer, value.historical);
            BinTools.writeBool(writer, value.archived);
            BinTools.writeI64(writer, value.revision);
            if (value.desc === undefined) {
                BinTools.writeByte(writer, 0);
            } else {
                BinTools.writeByte(writer, 1);
                BinTools.writeString(writer, value.desc);
            }
            if (value.requirements === undefined) {
                BinTools.writeByte(writer, 0);
            } else {
                BinTools.writeByte(writer, 1);
                BinTools.writeI32(writer, Array.from(value.requirements).length);
                for (const item of value.requirements) {
                    BinTools.writeString(writer, item);
                }
            }
            if (value.acceptance === undefined) {
                BinTools.writeByte(writer, 0);
            } else {
                BinTools.writeByte(writer, 1);
                BinTools.writeString(writer, value.acceptance);
            }
            if (value.assignee === undefined) {
                BinTools.writeByte(writer, 0);
            } else {
                BinTools.writeByte(writer, 1);
                BinTools.writeString(writer, value.assignee);
            }
            if (value.next === undefined) {
                BinTools.writeByte(writer, 0);
            } else {
                BinTools.writeByte(writer, 1);
                BinTools.writeString(writer, value.next);
            }
            if (value.workingRevision === undefined) {
                BinTools.writeByte(writer, 0);
            } else {
                BinTools.writeByte(writer, 1);
                BinTools.writeString(writer, value.workingRevision);
            }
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
            BinTools.writeBool(writer, value.reasonTruncated);
            if (value.continuations === undefined) {
                BinTools.writeByte(writer, 0);
            } else {
                BinTools.writeByte(writer, 1);
                BinTools.writeI32(writer, Array.from(value.continuations).length);
                for (const item of value.continuations) {
                    Continuation_UEBACodec.instance.encode(ctx, item, writer);
                }
            }
        }
    }
    
    public decode(ctx: BaboonCodecContext, reader: BaboonBinReader): ContextTask {
        if (this !== ContextTask_UEBACodec .lazyInstance.value) {
            return ContextTask_UEBACodec.lazyInstance.value.decode(ctx, reader)
        }
    
        const indexCount = BinTools.consumeIndex(reader, 18);
        if (ctx.useIndices && indexCount !== 18) throw new BaboonDecoderFailure("Unexpected UEBA index count: " + indexCount);
        const id = BinTools.readString(reader);
        const parent = (BinTools.readByte(reader) === 0 ? undefined : BinTools.readString(reader));
        const rootId = BinTools.readString(reader);
        const type_ = BinTools.readString(reader);
        const title = BinTools.readString(reader);
        const status = BinTools.readString(reader);
        const historical = BinTools.readBool(reader);
        const archived = BinTools.readBool(reader);
        const revision = BinTools.readI64(reader);
        const desc = (BinTools.readByte(reader) === 0 ? undefined : BinTools.readString(reader));
        const requirements = (BinTools.readByte(reader) === 0 ? undefined : Array.from({ length: BinTools.readI32(reader) }, () => BinTools.readString(reader)));
        const acceptance = (BinTools.readByte(reader) === 0 ? undefined : BinTools.readString(reader));
        const assignee = (BinTools.readByte(reader) === 0 ? undefined : BinTools.readString(reader));
        const next = (BinTools.readByte(reader) === 0 ? undefined : BinTools.readString(reader));
        const workingRevision = (BinTools.readByte(reader) === 0 ? undefined : BinTools.readString(reader));
        const lens = (BinTools.readByte(reader) === 0 ? undefined : BinTools.readString(reader));
        const verdict = (BinTools.readByte(reader) === 0 ? undefined : BinTools.readString(reader));
        const revisionReviewed = (BinTools.readByte(reader) === 0 ? undefined : BinTools.readString(reader));
        const reason = (BinTools.readByte(reader) === 0 ? undefined : BinTools.readString(reader));
        const recordedAt = (BinTools.readByte(reader) === 0 ? undefined : BinTools.readString(reader));
        const reasonTruncated = BinTools.readBool(reader);
        const continuations = (BinTools.readByte(reader) === 0 ? undefined : Array.from({ length: BinTools.readI32(reader) }, () => Continuation_UEBACodec.instance.decode(ctx, reader)));
        return new ContextTask(
            id,
            parent,
            rootId,
            type_,
            title,
            status,
            historical,
            archived,
            revision,
            desc,
            requirements,
            acceptance,
            assignee,
            next,
            workingRevision,
            lens,
            verdict,
            revisionReviewed,
            reason,
            recordedAt,
            reasonTruncated,
            continuations,
        );
    }

    public static readonly BaboonDomainVersion = '1.0.0'
    public baboonDomainVersion() {
        return ContextTask_UEBACodec.BaboonDomainVersion
    }
    public static readonly BaboonDomainIdentifier = 'ori.api'
    public baboonDomainIdentifier() {
        return ContextTask_UEBACodec.BaboonDomainIdentifier
    }
    public static readonly BaboonTypeIdentifier = 'ori.api/:#ContextTask'
    public baboonTypeIdentifier() {
        return ContextTask_UEBACodec.BaboonTypeIdentifier
    }

    public static lazyInstance = new Lazy(() => new ContextTask_UEBACodec())
    public static get instance(): ContextTask_UEBACodec {
        return ContextTask_UEBACodec.lazyInstance.value
    }
}