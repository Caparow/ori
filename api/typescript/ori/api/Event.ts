import {type BaboonGeneratedLatest} from '../../BaboonSharedRuntime'
import {BaboonBinReader, BaboonBinWriter, BaboonCodecContext, BaboonDecoderFailure, BaboonEncoderFailure, BaboonInt64, BinTools, Lazy} from '../../BaboonSharedRuntime'
import {Artifact, Artifact_JsonCodec, Artifact_UEBACodec} from './Artifact'
import {Author, Author_JsonCodec, Author_UEBACodec} from './Author'
import {Continuation, Continuation_JsonCodec, Continuation_UEBACodec} from './Continuation'
import {EventData, EventData_JsonCodec, EventData_UEBACodec} from './EventData'

export class Event implements BaboonGeneratedLatest {
    private readonly _lens: string | undefined;
    private readonly _verdict: string | undefined;
    private readonly _revisionReviewed: string | undefined;
    private readonly _type: string;
    private readonly _id: bigint | undefined;
    private readonly _eventId: string | undefined;
    private readonly _project: string | undefined;
    private readonly _taskId: string | undefined;
    private readonly _taskTitle: string | undefined;
    private readonly _taskType: string | undefined;
    private readonly _author: Author | undefined;
    private readonly _revision: bigint | undefined;
    private readonly _recordedAt: string | undefined;
    private readonly _recordedDate: string | undefined;
    private readonly _description: string | undefined;
    private readonly _reason: string | undefined;
    private readonly _status: string | undefined;
    private readonly _previousStatus: string | undefined;
    private readonly _previousVerdict: string | undefined;
    private readonly _newVerdict: string | undefined;
    private readonly _previousDisposition: string | undefined;
    private readonly _newStatus: string | undefined;
    private readonly _artifact: Artifact | undefined;
    private readonly _originalOwner: string | undefined;
    private readonly _evidence: string | undefined;
    private readonly _workingRevision: string | undefined;
    private readonly _truncated: boolean | undefined;
    private readonly _cursor: string | undefined;
    private readonly _continuations: Array<Continuation> | undefined;
    private readonly _title: string | undefined;
    private readonly _next: string | undefined;
    private readonly _payload: EventData | undefined;

    constructor(lens: string | undefined, verdict: string | undefined, revisionReviewed: string | undefined, type_: string, id: bigint | undefined, eventId: string | undefined, project: string | undefined, taskId: string | undefined, taskTitle: string | undefined, taskType: string | undefined, author: Author | undefined, revision: bigint | undefined, recordedAt: string | undefined, recordedDate: string | undefined, description: string | undefined, reason: string | undefined, status: string | undefined, previousStatus: string | undefined, previousVerdict: string | undefined, newVerdict: string | undefined, previousDisposition: string | undefined, newStatus: string | undefined, artifact: Artifact | undefined, originalOwner: string | undefined, evidence: string | undefined, workingRevision: string | undefined, truncated: boolean | undefined, cursor: string | undefined, continuations: Array<Continuation> | undefined, title: string | undefined, next: string | undefined, payload: EventData | undefined) {
        this._lens = lens
        this._verdict = verdict
        this._revisionReviewed = revisionReviewed
        this._type = type_
        this._id = id
        this._eventId = eventId
        this._project = project
        this._taskId = taskId
        this._taskTitle = taskTitle
        this._taskType = taskType
        this._author = author
        this._revision = revision
        this._recordedAt = recordedAt
        this._recordedDate = recordedDate
        this._description = description
        this._reason = reason
        this._status = status
        this._previousStatus = previousStatus
        this._previousVerdict = previousVerdict
        this._newVerdict = newVerdict
        this._previousDisposition = previousDisposition
        this._newStatus = newStatus
        this._artifact = artifact
        this._originalOwner = originalOwner
        this._evidence = evidence
        this._workingRevision = workingRevision
        this._truncated = truncated
        this._cursor = cursor
        this._continuations = continuations
        this._title = title
        this._next = next
        this._payload = payload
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
    public get type_(): string {
        return this._type;
    }
    public get id(): bigint | undefined {
        return this._id;
    }
    public get eventId(): string | undefined {
        return this._eventId;
    }
    public get project(): string | undefined {
        return this._project;
    }
    public get taskId(): string | undefined {
        return this._taskId;
    }
    public get taskTitle(): string | undefined {
        return this._taskTitle;
    }
    public get taskType(): string | undefined {
        return this._taskType;
    }
    public get author(): Author | undefined {
        return this._author;
    }
    public get revision(): bigint | undefined {
        return this._revision;
    }
    public get recordedAt(): string | undefined {
        return this._recordedAt;
    }
    public get recordedDate(): string | undefined {
        return this._recordedDate;
    }
    public get description(): string | undefined {
        return this._description;
    }
    public get reason(): string | undefined {
        return this._reason;
    }
    public get status(): string | undefined {
        return this._status;
    }
    public get previousStatus(): string | undefined {
        return this._previousStatus;
    }
    public get previousVerdict(): string | undefined {
        return this._previousVerdict;
    }
    public get newVerdict(): string | undefined {
        return this._newVerdict;
    }
    public get previousDisposition(): string | undefined {
        return this._previousDisposition;
    }
    public get newStatus(): string | undefined {
        return this._newStatus;
    }
    public get artifact(): Artifact | undefined {
        return this._artifact;
    }
    public get originalOwner(): string | undefined {
        return this._originalOwner;
    }
    public get evidence(): string | undefined {
        return this._evidence;
    }
    public get workingRevision(): string | undefined {
        return this._workingRevision;
    }
    public get truncated(): boolean | undefined {
        return this._truncated;
    }
    public get cursor(): string | undefined {
        return this._cursor;
    }
    public get continuations(): Array<Continuation> | undefined {
        return this._continuations;
    }
    public get title(): string | undefined {
        return this._title;
    }
    public get next(): string | undefined {
        return this._next;
    }
    public get payload(): EventData | undefined {
        return this._payload;
    }

    public toJSON(): Record<string, unknown> {
        return {
            lens: this._lens !== undefined ? this._lens : undefined,
            verdict: this._verdict !== undefined ? this._verdict : undefined,
            revisionReviewed: this._revisionReviewed !== undefined ? this._revisionReviewed : undefined,
            type: this._type,
            id: this._id !== undefined ? this._id : undefined,
            eventId: this._eventId !== undefined ? this._eventId : undefined,
            project: this._project !== undefined ? this._project : undefined,
            taskId: this._taskId !== undefined ? this._taskId : undefined,
            taskTitle: this._taskTitle !== undefined ? this._taskTitle : undefined,
            taskType: this._taskType !== undefined ? this._taskType : undefined,
            author: this._author !== undefined ? this._author : undefined,
            revision: this._revision !== undefined ? this._revision : undefined,
            recordedAt: this._recordedAt !== undefined ? this._recordedAt : undefined,
            recordedDate: this._recordedDate !== undefined ? this._recordedDate : undefined,
            description: this._description !== undefined ? this._description : undefined,
            reason: this._reason !== undefined ? this._reason : undefined,
            status: this._status !== undefined ? this._status : undefined,
            previousStatus: this._previousStatus !== undefined ? this._previousStatus : undefined,
            previousVerdict: this._previousVerdict !== undefined ? this._previousVerdict : undefined,
            newVerdict: this._newVerdict !== undefined ? this._newVerdict : undefined,
            previousDisposition: this._previousDisposition !== undefined ? this._previousDisposition : undefined,
            newStatus: this._newStatus !== undefined ? this._newStatus : undefined,
            artifact: this._artifact !== undefined ? this._artifact : undefined,
            originalOwner: this._originalOwner !== undefined ? this._originalOwner : undefined,
            evidence: this._evidence !== undefined ? this._evidence : undefined,
            workingRevision: this._workingRevision !== undefined ? this._workingRevision : undefined,
            truncated: this._truncated !== undefined ? this._truncated : undefined,
            cursor: this._cursor !== undefined ? this._cursor : undefined,
            continuations: this._continuations !== undefined ? this._continuations : undefined,
            title: this._title !== undefined ? this._title : undefined,
            next: this._next !== undefined ? this._next : undefined,
            payload: this._payload !== undefined ? this._payload : undefined
        };
    }

    public with(overrides: {lens?: string | undefined; verdict?: string | undefined; revisionReviewed?: string | undefined; type?: string; id?: bigint | undefined; eventId?: string | undefined; project?: string | undefined; taskId?: string | undefined; taskTitle?: string | undefined; taskType?: string | undefined; author?: Author | undefined; revision?: bigint | undefined; recordedAt?: string | undefined; recordedDate?: string | undefined; description?: string | undefined; reason?: string | undefined; status?: string | undefined; previousStatus?: string | undefined; previousVerdict?: string | undefined; newVerdict?: string | undefined; previousDisposition?: string | undefined; newStatus?: string | undefined; artifact?: Artifact | undefined; originalOwner?: string | undefined; evidence?: string | undefined; workingRevision?: string | undefined; truncated?: boolean | undefined; cursor?: string | undefined; continuations?: Array<Continuation> | undefined; title?: string | undefined; next?: string | undefined; payload?: EventData | undefined}): Event {
        return new Event(
            'lens' in overrides ? overrides.lens! : this._lens,
            'verdict' in overrides ? overrides.verdict! : this._verdict,
            'revisionReviewed' in overrides ? overrides.revisionReviewed! : this._revisionReviewed,
            'type' in overrides ? overrides.type! : this._type,
            'id' in overrides ? overrides.id! : this._id,
            'eventId' in overrides ? overrides.eventId! : this._eventId,
            'project' in overrides ? overrides.project! : this._project,
            'taskId' in overrides ? overrides.taskId! : this._taskId,
            'taskTitle' in overrides ? overrides.taskTitle! : this._taskTitle,
            'taskType' in overrides ? overrides.taskType! : this._taskType,
            'author' in overrides ? overrides.author! : this._author,
            'revision' in overrides ? overrides.revision! : this._revision,
            'recordedAt' in overrides ? overrides.recordedAt! : this._recordedAt,
            'recordedDate' in overrides ? overrides.recordedDate! : this._recordedDate,
            'description' in overrides ? overrides.description! : this._description,
            'reason' in overrides ? overrides.reason! : this._reason,
            'status' in overrides ? overrides.status! : this._status,
            'previousStatus' in overrides ? overrides.previousStatus! : this._previousStatus,
            'previousVerdict' in overrides ? overrides.previousVerdict! : this._previousVerdict,
            'newVerdict' in overrides ? overrides.newVerdict! : this._newVerdict,
            'previousDisposition' in overrides ? overrides.previousDisposition! : this._previousDisposition,
            'newStatus' in overrides ? overrides.newStatus! : this._newStatus,
            'artifact' in overrides ? overrides.artifact! : this._artifact,
            'originalOwner' in overrides ? overrides.originalOwner! : this._originalOwner,
            'evidence' in overrides ? overrides.evidence! : this._evidence,
            'workingRevision' in overrides ? overrides.workingRevision! : this._workingRevision,
            'truncated' in overrides ? overrides.truncated! : this._truncated,
            'cursor' in overrides ? overrides.cursor! : this._cursor,
            'continuations' in overrides ? overrides.continuations! : this._continuations,
            'title' in overrides ? overrides.title! : this._title,
            'next' in overrides ? overrides.next! : this._next,
            'payload' in overrides ? overrides.payload! : this._payload
        );
    }

    public static fromPlain(obj: {lens: string | undefined; verdict: string | undefined; revisionReviewed: string | undefined; type: string; id: bigint | undefined; eventId: string | undefined; project: string | undefined; taskId: string | undefined; taskTitle: string | undefined; taskType: string | undefined; author: Author | undefined; revision: bigint | undefined; recordedAt: string | undefined; recordedDate: string | undefined; description: string | undefined; reason: string | undefined; status: string | undefined; previousStatus: string | undefined; previousVerdict: string | undefined; newVerdict: string | undefined; previousDisposition: string | undefined; newStatus: string | undefined; artifact: Artifact | undefined; originalOwner: string | undefined; evidence: string | undefined; workingRevision: string | undefined; truncated: boolean | undefined; cursor: string | undefined; continuations: Array<Continuation> | undefined; title: string | undefined; next: string | undefined; payload: EventData | undefined}): Event {
        return new Event(
            obj.lens,
            obj.verdict,
            obj.revisionReviewed,
            obj.type,
            obj.id,
            obj.eventId,
            obj.project,
            obj.taskId,
            obj.taskTitle,
            obj.taskType,
            obj.author,
            obj.revision,
            obj.recordedAt,
            obj.recordedDate,
            obj.description,
            obj.reason,
            obj.status,
            obj.previousStatus,
            obj.previousVerdict,
            obj.newVerdict,
            obj.previousDisposition,
            obj.newStatus,
            obj.artifact,
            obj.originalOwner,
            obj.evidence,
            obj.workingRevision,
            obj.truncated,
            obj.cursor,
            obj.continuations,
            obj.title,
            obj.next,
            obj.payload
        );
    }

    public static readonly BaboonDomainVersion = '1.0.0'
    public baboonDomainVersion() {
        return Event.BaboonDomainVersion
    }
    public static readonly BaboonDomainIdentifier = 'ori.api'
    public baboonDomainIdentifier() {
        return Event.BaboonDomainIdentifier
    }
    public static readonly BaboonTypeIdentifier = 'ori.api/:#Event'
    public baboonTypeIdentifier() {
        return Event.BaboonTypeIdentifier
    }
    public static readonly BaboonSameInVersions = ["1.0.0"]
    public baboonSameInVersions() {
        return Event.BaboonSameInVersions
    }
    public static readonly BaboonForwardReadable: { readonly [version: string]: string } = { "1.0.0": "identical" }
    public baboonForwardReadable() {
        return Event.BaboonForwardReadable
    }
    public static readonly BaboonMinReaderVersions: { readonly [tier: string]: string } = { "json-additive": "1.0.0", "prefix-compact": "1.0.0", "prefix-any-mode": "1.0.0", "identical": "1.0.0" }
    public baboonMinReaderVersions() {
        return Event.BaboonMinReaderVersions
    }
    public static jsonCodec(): Event_JsonCodec {
        return Event_JsonCodec.instance
    }
    public static binCodec(): Event_UEBACodec {
        return Event_UEBACodec.instance
    }
}

export class Event_JsonCodec {
    public encode(ctx: BaboonCodecContext, value: Event): unknown {
        if (this !== Event_JsonCodec.lazyInstance.value) {
          return Event_JsonCodec.lazyInstance.value.encode(ctx, value)
        }
    
        return {
            "lens": value.lens === undefined ? null : value.lens,
            "verdict": value.verdict === undefined ? null : value.verdict,
            "revisionReviewed": value.revisionReviewed === undefined ? null : value.revisionReviewed,
            "type": value.type_,
            "id": value.id === undefined ? null : value.id.toString(),
            "eventId": value.eventId === undefined ? null : value.eventId,
            "project": value.project === undefined ? null : value.project,
            "taskId": value.taskId === undefined ? null : value.taskId,
            "taskTitle": value.taskTitle === undefined ? null : value.taskTitle,
            "taskType": value.taskType === undefined ? null : value.taskType,
            "author": value.author === undefined ? null : Author_JsonCodec.instance.encode(BaboonCodecContext.Default, value.author),
            "revision": value.revision === undefined ? null : value.revision.toString(),
            "recordedAt": value.recordedAt === undefined ? null : value.recordedAt,
            "recordedDate": value.recordedDate === undefined ? null : value.recordedDate,
            "description": value.description === undefined ? null : value.description,
            "reason": value.reason === undefined ? null : value.reason,
            "status": value.status === undefined ? null : value.status,
            "previousStatus": value.previousStatus === undefined ? null : value.previousStatus,
            "previousVerdict": value.previousVerdict === undefined ? null : value.previousVerdict,
            "newVerdict": value.newVerdict === undefined ? null : value.newVerdict,
            "previousDisposition": value.previousDisposition === undefined ? null : value.previousDisposition,
            "newStatus": value.newStatus === undefined ? null : value.newStatus,
            "artifact": value.artifact === undefined ? null : Artifact_JsonCodec.instance.encode(BaboonCodecContext.Default, value.artifact),
            "originalOwner": value.originalOwner === undefined ? null : value.originalOwner,
            "evidence": value.evidence === undefined ? null : value.evidence,
            "workingRevision": value.workingRevision === undefined ? null : value.workingRevision,
            "truncated": value.truncated === undefined ? null : value.truncated,
            "cursor": value.cursor === undefined ? null : value.cursor,
            "continuations": value.continuations === undefined ? null : Array.from(value.continuations).map(item => Continuation_JsonCodec.instance.encode(BaboonCodecContext.Default, item)),
            "title": value.title === undefined ? null : value.title,
            "next": value.next === undefined ? null : value.next,
            "payload": value.payload === undefined ? null : EventData_JsonCodec.instance.encode(BaboonCodecContext.Default, value.payload),
        }
    }
    public decode(ctx: BaboonCodecContext, json: unknown): Event {
        if (this !== Event_JsonCodec .lazyInstance.value) {
            return Event_JsonCodec.lazyInstance.value.decode(ctx, json)
        }
    
        const obj = json as Record<string, unknown>;
        return new Event (
            obj["lens"] === undefined || obj["lens"] === null ? undefined : obj["lens"] === undefined || obj["lens"] === null ? undefined : obj["lens"] as string,
            obj["verdict"] === undefined || obj["verdict"] === null ? undefined : obj["verdict"] === undefined || obj["verdict"] === null ? undefined : obj["verdict"] as string,
            obj["revisionReviewed"] === undefined || obj["revisionReviewed"] === null ? undefined : obj["revisionReviewed"] === undefined || obj["revisionReviewed"] === null ? undefined : obj["revisionReviewed"] as string,
            obj["type"] as string,
            obj["id"] === undefined || obj["id"] === null ? undefined : obj["id"] === undefined || obj["id"] === null ? undefined : BaboonInt64.read(obj["id"], "i64/u64"),
            obj["eventId"] === undefined || obj["eventId"] === null ? undefined : obj["eventId"] === undefined || obj["eventId"] === null ? undefined : obj["eventId"] as string,
            obj["project"] === undefined || obj["project"] === null ? undefined : obj["project"] === undefined || obj["project"] === null ? undefined : obj["project"] as string,
            obj["taskId"] === undefined || obj["taskId"] === null ? undefined : obj["taskId"] === undefined || obj["taskId"] === null ? undefined : obj["taskId"] as string,
            obj["taskTitle"] === undefined || obj["taskTitle"] === null ? undefined : obj["taskTitle"] === undefined || obj["taskTitle"] === null ? undefined : obj["taskTitle"] as string,
            obj["taskType"] === undefined || obj["taskType"] === null ? undefined : obj["taskType"] === undefined || obj["taskType"] === null ? undefined : obj["taskType"] as string,
            obj["author"] === undefined || obj["author"] === null ? undefined : obj["author"] === undefined || obj["author"] === null ? undefined : Author_JsonCodec.instance.decode(BaboonCodecContext.Default, obj["author"]),
            obj["revision"] === undefined || obj["revision"] === null ? undefined : obj["revision"] === undefined || obj["revision"] === null ? undefined : BaboonInt64.read(obj["revision"], "i64/u64"),
            obj["recordedAt"] === undefined || obj["recordedAt"] === null ? undefined : obj["recordedAt"] === undefined || obj["recordedAt"] === null ? undefined : obj["recordedAt"] as string,
            obj["recordedDate"] === undefined || obj["recordedDate"] === null ? undefined : obj["recordedDate"] === undefined || obj["recordedDate"] === null ? undefined : obj["recordedDate"] as string,
            obj["description"] === undefined || obj["description"] === null ? undefined : obj["description"] === undefined || obj["description"] === null ? undefined : obj["description"] as string,
            obj["reason"] === undefined || obj["reason"] === null ? undefined : obj["reason"] === undefined || obj["reason"] === null ? undefined : obj["reason"] as string,
            obj["status"] === undefined || obj["status"] === null ? undefined : obj["status"] === undefined || obj["status"] === null ? undefined : obj["status"] as string,
            obj["previousStatus"] === undefined || obj["previousStatus"] === null ? undefined : obj["previousStatus"] === undefined || obj["previousStatus"] === null ? undefined : obj["previousStatus"] as string,
            obj["previousVerdict"] === undefined || obj["previousVerdict"] === null ? undefined : obj["previousVerdict"] === undefined || obj["previousVerdict"] === null ? undefined : obj["previousVerdict"] as string,
            obj["newVerdict"] === undefined || obj["newVerdict"] === null ? undefined : obj["newVerdict"] === undefined || obj["newVerdict"] === null ? undefined : obj["newVerdict"] as string,
            obj["previousDisposition"] === undefined || obj["previousDisposition"] === null ? undefined : obj["previousDisposition"] === undefined || obj["previousDisposition"] === null ? undefined : obj["previousDisposition"] as string,
            obj["newStatus"] === undefined || obj["newStatus"] === null ? undefined : obj["newStatus"] === undefined || obj["newStatus"] === null ? undefined : obj["newStatus"] as string,
            obj["artifact"] === undefined || obj["artifact"] === null ? undefined : obj["artifact"] === undefined || obj["artifact"] === null ? undefined : Artifact_JsonCodec.instance.decode(BaboonCodecContext.Default, obj["artifact"]),
            obj["originalOwner"] === undefined || obj["originalOwner"] === null ? undefined : obj["originalOwner"] === undefined || obj["originalOwner"] === null ? undefined : obj["originalOwner"] as string,
            obj["evidence"] === undefined || obj["evidence"] === null ? undefined : obj["evidence"] === undefined || obj["evidence"] === null ? undefined : obj["evidence"] as string,
            obj["workingRevision"] === undefined || obj["workingRevision"] === null ? undefined : obj["workingRevision"] === undefined || obj["workingRevision"] === null ? undefined : obj["workingRevision"] as string,
            obj["truncated"] === undefined || obj["truncated"] === null ? undefined : obj["truncated"] === undefined || obj["truncated"] === null ? undefined : obj["truncated"] as boolean,
            obj["cursor"] === undefined || obj["cursor"] === null ? undefined : obj["cursor"] === undefined || obj["cursor"] === null ? undefined : obj["cursor"] as string,
            obj["continuations"] === undefined || obj["continuations"] === null ? undefined : obj["continuations"] === undefined || obj["continuations"] === null ? undefined : (obj["continuations"] as unknown[]).map(item => Continuation_JsonCodec.instance.decode(BaboonCodecContext.Default, item)),
            obj["title"] === undefined || obj["title"] === null ? undefined : obj["title"] === undefined || obj["title"] === null ? undefined : obj["title"] as string,
            obj["next"] === undefined || obj["next"] === null ? undefined : obj["next"] === undefined || obj["next"] === null ? undefined : obj["next"] as string,
            obj["payload"] === undefined || obj["payload"] === null ? undefined : obj["payload"] === undefined || obj["payload"] === null ? undefined : EventData_JsonCodec.instance.decode(BaboonCodecContext.Default, obj["payload"]),
        )
    }

    public static readonly BaboonDomainVersion = '1.0.0'
    public baboonDomainVersion() {
        return Event_JsonCodec.BaboonDomainVersion
    }
    public static readonly BaboonDomainIdentifier = 'ori.api'
    public baboonDomainIdentifier() {
        return Event_JsonCodec.BaboonDomainIdentifier
    }
    public static readonly BaboonTypeIdentifier = 'ori.api/:#Event'
    public baboonTypeIdentifier() {
        return Event_JsonCodec.BaboonTypeIdentifier
    }

    public static lazyInstance = new Lazy(() => new Event_JsonCodec())
    public static get instance(): Event_JsonCodec {
        return Event_JsonCodec.lazyInstance.value
    }
}

export class Event_UEBACodec {
    public encode(ctx: BaboonCodecContext, value: Event, writer: BaboonBinWriter): void {
        if (this !== Event_UEBACodec.lazyInstance.value) {
            Event_UEBACodec.lazyInstance.value.encode(ctx, value, writer); return;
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
                if (value.id === undefined) {
                BinTools.writeByte(buffer, 0);
            } else {
                BinTools.writeByte(buffer, 1);
                BinTools.writeI64(buffer, value.id);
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
                if (value.eventId === undefined) {
                BinTools.writeByte(buffer, 0);
            } else {
                BinTools.writeByte(buffer, 1);
                BinTools.writeString(buffer, value.eventId);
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
                if (value.taskTitle === undefined) {
                BinTools.writeByte(buffer, 0);
            } else {
                BinTools.writeByte(buffer, 1);
                BinTools.writeString(buffer, value.taskTitle);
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
                if (value.taskType === undefined) {
                BinTools.writeByte(buffer, 0);
            } else {
                BinTools.writeByte(buffer, 1);
                BinTools.writeString(buffer, value.taskType);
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
                if (value.author === undefined) {
                BinTools.writeByte(buffer, 0);
            } else {
                BinTools.writeByte(buffer, 1);
                Author_UEBACodec.instance.encode(ctx, value.author, buffer);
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
                if (value.revision === undefined) {
                BinTools.writeByte(buffer, 0);
            } else {
                BinTools.writeByte(buffer, 1);
                BinTools.writeI64(buffer, value.revision);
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
                if (value.recordedDate === undefined) {
                BinTools.writeByte(buffer, 0);
            } else {
                BinTools.writeByte(buffer, 1);
                BinTools.writeString(buffer, value.recordedDate);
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
                if (value.description === undefined) {
                BinTools.writeByte(buffer, 0);
            } else {
                BinTools.writeByte(buffer, 1);
                BinTools.writeString(buffer, value.description);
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
                if (value.status === undefined) {
                BinTools.writeByte(buffer, 0);
            } else {
                BinTools.writeByte(buffer, 1);
                BinTools.writeString(buffer, value.status);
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
                if (value.previousStatus === undefined) {
                BinTools.writeByte(buffer, 0);
            } else {
                BinTools.writeByte(buffer, 1);
                BinTools.writeString(buffer, value.previousStatus);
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
                if (value.previousVerdict === undefined) {
                BinTools.writeByte(buffer, 0);
            } else {
                BinTools.writeByte(buffer, 1);
                BinTools.writeString(buffer, value.previousVerdict);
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
                if (value.newVerdict === undefined) {
                BinTools.writeByte(buffer, 0);
            } else {
                BinTools.writeByte(buffer, 1);
                BinTools.writeString(buffer, value.newVerdict);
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
                if (value.previousDisposition === undefined) {
                BinTools.writeByte(buffer, 0);
            } else {
                BinTools.writeByte(buffer, 1);
                BinTools.writeString(buffer, value.previousDisposition);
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
                if (value.newStatus === undefined) {
                BinTools.writeByte(buffer, 0);
            } else {
                BinTools.writeByte(buffer, 1);
                BinTools.writeString(buffer, value.newStatus);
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
                if (value.artifact === undefined) {
                BinTools.writeByte(buffer, 0);
            } else {
                BinTools.writeByte(buffer, 1);
                Artifact_UEBACodec.instance.encode(ctx, value.artifact, buffer);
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
                if (value.originalOwner === undefined) {
                BinTools.writeByte(buffer, 0);
            } else {
                BinTools.writeByte(buffer, 1);
                BinTools.writeString(buffer, value.originalOwner);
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
                if (value.evidence === undefined) {
                BinTools.writeByte(buffer, 0);
            } else {
                BinTools.writeByte(buffer, 1);
                BinTools.writeString(buffer, value.evidence);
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
                if (value.truncated === undefined) {
                BinTools.writeByte(buffer, 0);
            } else {
                BinTools.writeByte(buffer, 1);
                BinTools.writeBool(buffer, value.truncated);
            }
                const after = buffer.position();
                const length = after - before;
                if (!(length >= 1)) throw new BaboonEncoderFailure("Invalid UEBA field length: " + length);
                if (!([2, 1].includes(length))) throw new BaboonEncoderFailure("Invalid UEBA field length: " + length);
                BinTools.writeI32(writer, length);
            }
            {
                const before = buffer.position();
                if (before > 2147483647) throw new BaboonEncoderFailure("UEBA index offset exceeds i32");
            BinTools.writeI32(writer, before);
                if (value.cursor === undefined) {
                BinTools.writeByte(buffer, 0);
            } else {
                BinTools.writeByte(buffer, 1);
                BinTools.writeString(buffer, value.cursor);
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
            {
                const before = buffer.position();
                if (before > 2147483647) throw new BaboonEncoderFailure("UEBA index offset exceeds i32");
            BinTools.writeI32(writer, before);
                if (value.title === undefined) {
                BinTools.writeByte(buffer, 0);
            } else {
                BinTools.writeByte(buffer, 1);
                BinTools.writeString(buffer, value.title);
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
                if (value.payload === undefined) {
                BinTools.writeByte(buffer, 0);
            } else {
                BinTools.writeByte(buffer, 1);
                EventData_UEBACodec.instance.encode(ctx, value.payload, buffer);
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
            BinTools.writeString(writer, value.type_);
            if (value.id === undefined) {
                BinTools.writeByte(writer, 0);
            } else {
                BinTools.writeByte(writer, 1);
                BinTools.writeI64(writer, value.id);
            }
            if (value.eventId === undefined) {
                BinTools.writeByte(writer, 0);
            } else {
                BinTools.writeByte(writer, 1);
                BinTools.writeString(writer, value.eventId);
            }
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
            if (value.taskTitle === undefined) {
                BinTools.writeByte(writer, 0);
            } else {
                BinTools.writeByte(writer, 1);
                BinTools.writeString(writer, value.taskTitle);
            }
            if (value.taskType === undefined) {
                BinTools.writeByte(writer, 0);
            } else {
                BinTools.writeByte(writer, 1);
                BinTools.writeString(writer, value.taskType);
            }
            if (value.author === undefined) {
                BinTools.writeByte(writer, 0);
            } else {
                BinTools.writeByte(writer, 1);
                Author_UEBACodec.instance.encode(ctx, value.author, writer);
            }
            if (value.revision === undefined) {
                BinTools.writeByte(writer, 0);
            } else {
                BinTools.writeByte(writer, 1);
                BinTools.writeI64(writer, value.revision);
            }
            if (value.recordedAt === undefined) {
                BinTools.writeByte(writer, 0);
            } else {
                BinTools.writeByte(writer, 1);
                BinTools.writeString(writer, value.recordedAt);
            }
            if (value.recordedDate === undefined) {
                BinTools.writeByte(writer, 0);
            } else {
                BinTools.writeByte(writer, 1);
                BinTools.writeString(writer, value.recordedDate);
            }
            if (value.description === undefined) {
                BinTools.writeByte(writer, 0);
            } else {
                BinTools.writeByte(writer, 1);
                BinTools.writeString(writer, value.description);
            }
            if (value.reason === undefined) {
                BinTools.writeByte(writer, 0);
            } else {
                BinTools.writeByte(writer, 1);
                BinTools.writeString(writer, value.reason);
            }
            if (value.status === undefined) {
                BinTools.writeByte(writer, 0);
            } else {
                BinTools.writeByte(writer, 1);
                BinTools.writeString(writer, value.status);
            }
            if (value.previousStatus === undefined) {
                BinTools.writeByte(writer, 0);
            } else {
                BinTools.writeByte(writer, 1);
                BinTools.writeString(writer, value.previousStatus);
            }
            if (value.previousVerdict === undefined) {
                BinTools.writeByte(writer, 0);
            } else {
                BinTools.writeByte(writer, 1);
                BinTools.writeString(writer, value.previousVerdict);
            }
            if (value.newVerdict === undefined) {
                BinTools.writeByte(writer, 0);
            } else {
                BinTools.writeByte(writer, 1);
                BinTools.writeString(writer, value.newVerdict);
            }
            if (value.previousDisposition === undefined) {
                BinTools.writeByte(writer, 0);
            } else {
                BinTools.writeByte(writer, 1);
                BinTools.writeString(writer, value.previousDisposition);
            }
            if (value.newStatus === undefined) {
                BinTools.writeByte(writer, 0);
            } else {
                BinTools.writeByte(writer, 1);
                BinTools.writeString(writer, value.newStatus);
            }
            if (value.artifact === undefined) {
                BinTools.writeByte(writer, 0);
            } else {
                BinTools.writeByte(writer, 1);
                Artifact_UEBACodec.instance.encode(ctx, value.artifact, writer);
            }
            if (value.originalOwner === undefined) {
                BinTools.writeByte(writer, 0);
            } else {
                BinTools.writeByte(writer, 1);
                BinTools.writeString(writer, value.originalOwner);
            }
            if (value.evidence === undefined) {
                BinTools.writeByte(writer, 0);
            } else {
                BinTools.writeByte(writer, 1);
                BinTools.writeString(writer, value.evidence);
            }
            if (value.workingRevision === undefined) {
                BinTools.writeByte(writer, 0);
            } else {
                BinTools.writeByte(writer, 1);
                BinTools.writeString(writer, value.workingRevision);
            }
            if (value.truncated === undefined) {
                BinTools.writeByte(writer, 0);
            } else {
                BinTools.writeByte(writer, 1);
                BinTools.writeBool(writer, value.truncated);
            }
            if (value.cursor === undefined) {
                BinTools.writeByte(writer, 0);
            } else {
                BinTools.writeByte(writer, 1);
                BinTools.writeString(writer, value.cursor);
            }
            if (value.continuations === undefined) {
                BinTools.writeByte(writer, 0);
            } else {
                BinTools.writeByte(writer, 1);
                BinTools.writeI32(writer, Array.from(value.continuations).length);
                for (const item of value.continuations) {
                    Continuation_UEBACodec.instance.encode(ctx, item, writer);
                }
            }
            if (value.title === undefined) {
                BinTools.writeByte(writer, 0);
            } else {
                BinTools.writeByte(writer, 1);
                BinTools.writeString(writer, value.title);
            }
            if (value.next === undefined) {
                BinTools.writeByte(writer, 0);
            } else {
                BinTools.writeByte(writer, 1);
                BinTools.writeString(writer, value.next);
            }
            if (value.payload === undefined) {
                BinTools.writeByte(writer, 0);
            } else {
                BinTools.writeByte(writer, 1);
                EventData_UEBACodec.instance.encode(ctx, value.payload, writer);
            }
        }
    }
    
    public decode(ctx: BaboonCodecContext, reader: BaboonBinReader): Event {
        if (this !== Event_UEBACodec .lazyInstance.value) {
            return Event_UEBACodec.lazyInstance.value.decode(ctx, reader)
        }
    
        const indexCount = BinTools.consumeIndex(reader, 32);
        if (ctx.useIndices && indexCount !== 32) throw new BaboonDecoderFailure("Unexpected UEBA index count: " + indexCount);
        const lens = (BinTools.readByte(reader) === 0 ? undefined : BinTools.readString(reader));
        const verdict = (BinTools.readByte(reader) === 0 ? undefined : BinTools.readString(reader));
        const revisionReviewed = (BinTools.readByte(reader) === 0 ? undefined : BinTools.readString(reader));
        const type_ = BinTools.readString(reader);
        const id = (BinTools.readByte(reader) === 0 ? undefined : BinTools.readI64(reader));
        const eventId = (BinTools.readByte(reader) === 0 ? undefined : BinTools.readString(reader));
        const project = (BinTools.readByte(reader) === 0 ? undefined : BinTools.readString(reader));
        const taskId = (BinTools.readByte(reader) === 0 ? undefined : BinTools.readString(reader));
        const taskTitle = (BinTools.readByte(reader) === 0 ? undefined : BinTools.readString(reader));
        const taskType = (BinTools.readByte(reader) === 0 ? undefined : BinTools.readString(reader));
        const author = (BinTools.readByte(reader) === 0 ? undefined : Author_UEBACodec.instance.decode(ctx, reader));
        const revision = (BinTools.readByte(reader) === 0 ? undefined : BinTools.readI64(reader));
        const recordedAt = (BinTools.readByte(reader) === 0 ? undefined : BinTools.readString(reader));
        const recordedDate = (BinTools.readByte(reader) === 0 ? undefined : BinTools.readString(reader));
        const description = (BinTools.readByte(reader) === 0 ? undefined : BinTools.readString(reader));
        const reason = (BinTools.readByte(reader) === 0 ? undefined : BinTools.readString(reader));
        const status = (BinTools.readByte(reader) === 0 ? undefined : BinTools.readString(reader));
        const previousStatus = (BinTools.readByte(reader) === 0 ? undefined : BinTools.readString(reader));
        const previousVerdict = (BinTools.readByte(reader) === 0 ? undefined : BinTools.readString(reader));
        const newVerdict = (BinTools.readByte(reader) === 0 ? undefined : BinTools.readString(reader));
        const previousDisposition = (BinTools.readByte(reader) === 0 ? undefined : BinTools.readString(reader));
        const newStatus = (BinTools.readByte(reader) === 0 ? undefined : BinTools.readString(reader));
        const artifact = (BinTools.readByte(reader) === 0 ? undefined : Artifact_UEBACodec.instance.decode(ctx, reader));
        const originalOwner = (BinTools.readByte(reader) === 0 ? undefined : BinTools.readString(reader));
        const evidence = (BinTools.readByte(reader) === 0 ? undefined : BinTools.readString(reader));
        const workingRevision = (BinTools.readByte(reader) === 0 ? undefined : BinTools.readString(reader));
        const truncated = (BinTools.readByte(reader) === 0 ? undefined : BinTools.readBool(reader));
        const cursor = (BinTools.readByte(reader) === 0 ? undefined : BinTools.readString(reader));
        const continuations = (BinTools.readByte(reader) === 0 ? undefined : Array.from({ length: BinTools.readI32(reader) }, () => Continuation_UEBACodec.instance.decode(ctx, reader)));
        const title = (BinTools.readByte(reader) === 0 ? undefined : BinTools.readString(reader));
        const next = (BinTools.readByte(reader) === 0 ? undefined : BinTools.readString(reader));
        const payload = (BinTools.readByte(reader) === 0 ? undefined : EventData_UEBACodec.instance.decode(ctx, reader));
        return new Event(
            lens,
            verdict,
            revisionReviewed,
            type_,
            id,
            eventId,
            project,
            taskId,
            taskTitle,
            taskType,
            author,
            revision,
            recordedAt,
            recordedDate,
            description,
            reason,
            status,
            previousStatus,
            previousVerdict,
            newVerdict,
            previousDisposition,
            newStatus,
            artifact,
            originalOwner,
            evidence,
            workingRevision,
            truncated,
            cursor,
            continuations,
            title,
            next,
            payload,
        );
    }

    public static readonly BaboonDomainVersion = '1.0.0'
    public baboonDomainVersion() {
        return Event_UEBACodec.BaboonDomainVersion
    }
    public static readonly BaboonDomainIdentifier = 'ori.api'
    public baboonDomainIdentifier() {
        return Event_UEBACodec.BaboonDomainIdentifier
    }
    public static readonly BaboonTypeIdentifier = 'ori.api/:#Event'
    public baboonTypeIdentifier() {
        return Event_UEBACodec.BaboonTypeIdentifier
    }

    public static lazyInstance = new Lazy(() => new Event_UEBACodec())
    public static get instance(): Event_UEBACodec {
        return Event_UEBACodec.lazyInstance.value
    }
}